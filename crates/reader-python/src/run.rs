use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{CodeRead, LeftOutReason, ReaderError};

use crate::apps::{self, Apps, PyFiles};
use crate::keep::{self, Code, Plan};
use crate::manifest::normal;
use crate::paths::{INIT, Repo, at_or_below, file_name, in_folder};
use crate::resolve::{Modules, Search};

/// The state of a run after its last round.
pub(crate) struct Run {
    pub apps: Apps,
    pub plan: BTreeMap<String, Code>,
    pub kept: BTreeSet<String>,
    /// The code files of no App, outside the dropped App folders.
    pub loose: BTreeSet<String>,
    /// The folders that `INSTALLED_APPS` names.
    pub installed: BTreeSet<String>,
}

/// The packages of the repository that each App names: the other Apps.
pub(crate) fn packages(apps: &Apps) -> Vec<Vec<usize>> {
    let mut list = links(apps);
    list.iter_mut().for_each(|links| {
        links.sort_unstable();
        links.dedup();
    });
    list.into_iter()
        .map(|links| links.into_iter().map(|(to, ..)| to).collect())
        .collect()
}

/// The same, with the file and the line of each name (32c).
pub(crate) fn links(apps: &Apps) -> Vec<Vec<(usize, String, u32)>> {
    let mut by_name: HashMap<String, Vec<usize>> = HashMap::new();
    let mut by_folder: HashMap<&str, usize> = HashMap::new();
    for (at, app) in apps.list.iter().enumerate() {
        by_folder.insert(&app.folder, at);
        if let Some(name) = apps.manifest(at).and_then(|m| m.name.as_deref()) {
            by_name.entry(normal(name)).or_default().push(at);
        }
    }
    (0..apps.list.len())
        .map(|at| {
            let Some(manifest) = apps.manifest(at) else {
                return Vec::new();
            };
            let named = manifest.requires.iter().filter_map(|required| {
                match by_name.get(&required.name)?.as_slice() {
                    [to] => Some((*to, required.path.clone(), required.line)),
                    _ => None,
                }
            });
            let local = manifest.locals.iter().filter_map(|(folder, path, line)| {
                Some((*by_folder.get(folder.as_str())?, path.clone(), *line))
            });
            named.chain(local).filter(|(to, ..)| *to != at).collect()
        })
        .collect()
}

/// The run of the reader before its facts: the Apps, the plan of each code
/// file, the parse of the kept files, and the files that an import or
/// `INSTALLED_APPS` brings back (32b). An App that keeps no code file is no
/// App (32a), and the run is made again without it; each file is parsed one
/// time.
///
/// # Errors
///
/// `ReadFailed` when a file cannot be read; `Internal` when a parse child
/// fails.
pub(crate) fn run(repo: &Repo<'_>, files: &mut PyFiles) -> Result<Run, ReaderError> {
    let mut apps = apps::find(repo, files)?;
    let mut dropped: Vec<String> = Vec::new();
    loop {
        let (mut plan, loose) = keep::plan(repo, &apps);
        let (kept, installed) = keep_files(repo, &apps, &mut plan, files)?;
        let used: BTreeSet<usize> = kept
            .iter()
            .filter(|path| !is_quiet(files, path))
            .map(|path| plan[path].app)
            .collect();
        if used.len() == apps.list.len() {
            let loose = loose
                .into_iter()
                .filter(|path| !dropped.iter().any(|folder| at_or_below(folder, path)))
                .collect();
            return Ok(Run {
                apps,
                plan,
                kept,
                loose,
                installed,
            });
        }
        let (stay, empty): (Vec<_>, Vec<_>) = apps
            .list
            .iter()
            .cloned()
            .enumerate()
            .partition(|(at, _)| used.contains(at));
        // A folder with only a manifest, for example the root of a
        // workspace, does not hide the loose files below it.
        dropped.extend(
            empty
                .into_iter()
                .map(|(_, app)| app.folder)
                .filter(|folder| folder != "."),
        );
        apps = Apps::with(stay.into_iter().map(|(_, app)| app).collect(), &apps);
    }
}

/// True for an `__init__.py` that is no box (32b, D615).
pub(crate) fn is_quiet(files: &PyFiles, path: &str) -> bool {
    file_name(path) == INIT && files.code(path).is_some_and(|file| file.quiet)
}

/// Parses the kept files, round by round: an import can bring back a file
/// that the plan left out, unless it is a test, a migration of Django, a
/// generated file or third-party code.
fn keep_files(
    repo: &Repo<'_>,
    apps: &Apps,
    plan: &mut BTreeMap<String, Code>,
    files: &mut PyFiles,
) -> Result<(BTreeSet<String>, BTreeSet<String>), ReaderError> {
    let modules = Modules::new(repo, apps, packages(apps));
    let mut kept = BTreeSet::new();
    let mut installed = BTreeSet::new();
    let mut round: BTreeSet<String> = plan
        .iter()
        .filter(|(_, code)| code.plan == Plan::Kept)
        .map(|(path, _)| path.clone())
        .collect();
    while !round.is_empty() {
        files.read_all(&round)?;
        round.retain(|path| {
            let generated = matches!(
                files.reply(path),
                Some(CodeRead::Code {
                    generated: true,
                    ..
                })
            );
            // A notebook of another language is no code of Python.
            let foreign = files.code(path).is_some_and(|file| file.foreign);
            if let Some(code) = plan.get_mut(path) {
                if generated {
                    code.plan = Plan::Left(LeftOutReason::Generated);
                } else if foreign {
                    code.plan = Plan::Outside;
                }
            }
            !generated && !foreign
        });
        let reached = reached(&modules, plan, &round, files)?;
        kept.append(&mut round);
        for path in &kept {
            let app = plan[path].app;
            for folder in installed_of(&modules, app, path, files) {
                installed.insert(folder);
            }
        }
        for path in reached {
            let Some(code) = plan.get_mut(&path) else {
                continue;
            };
            let back = match code.plan {
                Plan::Kept => false,
                Plan::Outside => true,
                Plan::Left(LeftOutReason::Scripts) => !is_migration(&path),
                Plan::Left(reason) => !matches!(
                    reason,
                    LeftOutReason::Tests | LeftOutReason::Generated | LeftOutReason::ThirdParty
                ),
            };
            // `ab_test.py` can be code of the app: only a file in a folder
            // of tests is a test for sure.
            let model = code.plan == Plan::Left(LeftOutReason::Tests)
                && keep::by_folder(repo, ".", &path).is_none()
                && !file_name(&path).starts_with("test")
                && file_name(&path) != "conftest.py";
            if back || model {
                code.plan = Plan::Kept;
                round.insert(path);
            }
        }
        for folder in &installed {
            let start = format!("{folder}/");
            for (path, code) in plan.range_mut(start.clone()..) {
                if !path.starts_with(&start) {
                    break;
                }
                if matches!(
                    code.plan,
                    Plan::Left(LeftOutReason::Examples | LeftOutReason::Scripts)
                ) && keep::of_installed(repo, folder, path) == Plan::Kept
                {
                    code.plan = Plan::Kept;
                    round.insert(path.clone());
                }
            }
        }
    }
    Ok((kept, installed))
}

/// True for a file that Django writes: `0001_initial.py` in `migrations/`.
/// Another file there is code of the app when the app imports it.
fn is_migration(path: &str) -> bool {
    let digits = file_name(path)
        .bytes()
        .take_while(u8::is_ascii_digit)
        .count();
    digits >= 4 && path.contains("migrations/")
}

/// The files that the imports of some files reach. A name can go through a
/// file that is left out: it is parsed for its names.
fn reached(
    modules: &Modules<'_>,
    plan: &BTreeMap<String, Code>,
    round: &BTreeSet<String>,
    files: &mut PyFiles,
) -> Result<BTreeSet<String>, ReaderError> {
    let mut found = BTreeSet::new();
    let mut todo: Vec<&String> = round.iter().collect();
    loop {
        let mut again = Vec::new();
        let mut needed = BTreeSet::new();
        {
            let search = Search::new(modules, files);
            for path in todo {
                let imports = files.code(path).map_or(&[][..], |file| &file.imports);
                for import in imports {
                    let to = search.import(plan[path].app, path, import);
                    found.extend(to.files.into_iter().map(|reached| reached.path));
                }
                let mut more = search.needed.borrow_mut();
                if !more.is_empty() {
                    again.push(path);
                    needed.append(&mut more);
                }
            }
        }
        if again.is_empty() {
            return Ok(found);
        }
        files.read_all(&needed)?;
        todo = again;
    }
}

/// The folders of the repository that `INSTALLED_APPS` of a file names: a
/// module, or the class of its configuration.
fn installed_of(modules: &Modules<'_>, app: usize, path: &str, files: &PyFiles) -> Vec<String> {
    let settings = files.code(path).map_or(&[][..], |file| &file.settings);
    settings
        .iter()
        .filter(|setting| setting.name == "INSTALLED_APPS")
        .flat_map(|setting| &setting.texts)
        .filter_map(|(name, _)| {
            let module = name
                .split_once(".apps.")
                .map_or(name.as_str(), |(module, _)| module);
            folder_of_module(modules, app, path, module)
        })
        .collect()
}

/// The folder of a package by its dotted name.
fn folder_of_module(modules: &Modules<'_>, app: usize, from: &str, name: &str) -> Option<String> {
    use crate::resolve::Module;
    match modules.absolute(app, from, name)?.0 {
        Module::Folder(folder) => Some(folder),
        Module::File(path) => path.strip_suffix(&in_folder("", INIT)).map(str::to_owned),
    }
}

#[cfg(test)]
mod tests;
