//! The facts of a run (19a to 19c): the parts, the relations of the
//! imports and of the `package.json` files, the files that are not owned,
//! and what the map did not look for.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use ikarita_model::{
    FactKind, Facts, LeftOutReason, NotLookedFor, Place, ReaderError, StableName, UsesFact,
    UsesTarget,
};

use crate::apps::{Owner, Source};
use crate::child::Read;
use crate::entries::{
    COMPONENTS, DYNAMIC, ImportEntries, LOADS, LOOSE, OVER_FILES, OVER_IMPORTS, PARTIAL, REFUSED,
    UNREADABLE, entry,
};
use crate::kinds::{JS_APP, JS_FILE};
use crate::leave;
use crate::parts::{AppFacts, parts};
use crate::paths::{folder_of, is_code, is_component};
use crate::resolve::Target;
use crate::run::Run;
use crate::scan::Repo;
use crate::word::{self, words};

/// The most kept code files of a repository (19a).
pub(crate) const FILES: usize = 20_000;

/// The facts of a run. `unreadable` holds the configuration files of
/// TypeScript that cannot be read.
pub(crate) fn facts(
    repo: &Repo<'_>,
    run: &Run,
    unreadable: &BTreeSet<String>,
) -> Result<Facts, ReaderError> {
    let mut entries: Vec<NotLookedFor> = Vec::new();
    let (kept, over) = within(run.status.kept.iter().cloned().collect(), FILES);
    entries.extend(over.map(|first| entry(OVER_FILES, Some(Place::file(&first)))));
    let names: HashSet<&str> = run
        .apps
        .list
        .iter()
        .filter(|app| app.source == Source::Package)
        .filter_map(|app| repo.packages.get(app.folder.as_str())?.name.as_deref())
        .collect();
    let mut app_facts = Vec::with_capacity(run.apps.list.len());
    for (at, app) in run.apps.list.iter().enumerate() {
        let mine = |path: &str| run.apps.owner(repo, path) == Owner::App(at);
        let package = (app.source == Source::Package)
            .then(|| repo.packages.get(app.folder.as_str()))
            .flatten();
        let worker = repo
            .workers
            .iter()
            .any(|w| w.mains.iter().any(|m| repo.has(m) && is_code(m) && mine(m)));
        let scripted = package.is_some_and(|package| {
            package.scripts.iter().any(|script| {
                crate::apps::script_files(script, &app.folder)
                    .iter()
                    .any(|path| kept.contains(path) && mine(path))
            })
        });
        let served = repo.workers.iter().any(|w| {
            w.served.iter().any(|path| {
                run.apps.owner(repo, &crate::paths::in_folder(path, "x")) == Owner::App(at)
            })
        });
        let found = word::Facts {
            package,
            worker,
            scripted,
            served,
            names: &names,
        };
        let configuration = run
            .status
            .left
            .iter()
            .filter(|(path, reason)| {
                **reason == LeftOutReason::Configuration
                    && folder_of(path) == app.folder
                    && mine(path)
            })
            .map(|(path, _)| path.clone())
            .collect();
        let mut left_out: BTreeMap<LeftOutReason, u32> = BTreeMap::new();
        for (path, reason) in &run.status.left {
            if mine(path) {
                *left_out.entry(*reason).or_default() += 1;
            }
        }
        app_facts.push(AppFacts {
            words: words(repo, app, &found),
            entries: &run.entries[at].first,
            configuration,
            left_out: left_out.into_iter().collect(),
        });
    }
    let parts = parts(repo, &run.apps, &kept, &app_facts, &run.reads)?;
    let mut uses = Vec::new();
    let mut imports = ImportEntries::default();
    for path in &kept {
        let Owner::App(at) = run.apps.owner(repo, path) else {
            continue;
        };
        let from = StableName::of_path(&JS_FILE, path).map_err(internal)?;
        let mut lowest: BTreeMap<StableName, u32> = BTreeMap::new();
        for (target, line) in run.resolved.get(path).into_iter().flatten() {
            let to = match target {
                Target::File(to) if kept.contains(to) && to != path => {
                    StableName::of_path(&JS_FILE, to).map_err(internal)?
                }
                Target::App(app) if *app != at => {
                    StableName::of_path(&JS_APP, &run.apps.list[*app].folder).map_err(internal)?
                }
                Target::File(to) => {
                    let types = [".d.ts", ".d.mts", ".d.cts"]
                        .iter()
                        .any(|end| to.ends_with(end));
                    if to != path && !types {
                        imports.add(target, Place::line(path, *line), true);
                    }
                    continue;
                }
                _ => {
                    imports.add(target, Place::line(path, *line), false);
                    continue;
                }
            };
            let low = lowest.entry(to).or_insert(*line);
            *low = (*low).min(*line);
        }
        uses.extend(lowest.into_iter().map(|(to, line)| UsesFact {
            from: from.clone(),
            target: UsesTarget::Part(to),
            fact: FactKind::Import,
            name: None,
            place: Place::line(path, line),
        }));
        entries.extend(file_entries(path, run.reads.get(path)));
    }
    uses.extend(package_dependencies(repo, run)?);
    let found = crate::packages::found(repo, run, &kept)?;
    entries.extend(found.entries);
    entries.extend(imports.finish());
    entries.extend(loose(repo, run));
    if repo
        .files
        .iter()
        .any(|path| is_component(path) && !crate::paths::is_skipped(path))
    {
        entries.push(entry(COMPONENTS, None));
    }
    let candidates = repo.packages.iter().filter(|(folder, package)| {
        (!package.readable || package.over_limit) && crate::apps::is_candidate(folder)
    });
    entries
        .extend(candidates.map(|(_, package)| entry(UNREADABLE, Some(Place::file(&package.path)))));
    entries.extend(
        unreadable
            .iter()
            .map(|path| entry(UNREADABLE, Some(Place::file(path)))),
    );
    let mut facts = Facts {
        parts,
        uses,
        not_owned: not_owned(repo, run),
        not_looked_for: entries,
        served: Vec::new(),
        packages: found.packages,
        variables: found.variables,
        runs: Vec::new(),
    };
    crate::vercel::add(repo, &run.apps, &mut facts)?;
    facts.sort();
    facts.check_unique_names()?;
    Ok(facts)
}

/// The first `limit` files in byte order, and the first file over it.
fn within(kept: BTreeSet<String>, limit: usize) -> (BTreeSet<String>, Option<String>) {
    let over = kept.iter().nth(limit).cloned();
    (kept.into_iter().take(limit).collect(), over)
}

fn internal(error: ikarita_model::NameError) -> ReaderError {
    ReaderError::Internal {
        message: error.to_string(),
    }
}

/// The entries of the content of one kept file.
fn file_entries(path: &str, read: Option<&Read>) -> Vec<NotLookedFor> {
    match read {
        Some(Read::Refused) => vec![entry(REFUSED, Some(Place::file(path)))],
        Some(Read::File { file, .. }) => {
            let mut list = Vec::new();
            if let Some(line) = file.dynamic {
                list.push(entry(DYNAMIC, Some(Place::line(path, line))));
            }
            if let Some(line) = file.loads {
                list.push(entry(LOADS, Some(Place::line(path, line))));
            }
            if file.partial {
                list.push(entry(PARTIAL, Some(Place::file(path))));
            }
            if file.over {
                list.push(entry(OVER_IMPORTS, Some(Place::file(path))));
            }
            list
        }
        _ => Vec::new(),
    }
}

/// A `package-dependency` for each name of a runtime list that is the name
/// of exactly one other App (19c).
fn package_dependencies(repo: &Repo<'_>, run: &Run) -> Result<Vec<UsesFact>, ReaderError> {
    let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
    for (at, app) in run.apps.list.iter().enumerate() {
        if app.source != Source::Package {
            continue;
        }
        if let Some(name) = repo
            .packages
            .get(app.folder.as_str())
            .and_then(|p| p.name.as_deref())
        {
            by_name.entry(name).or_default().push(at);
        }
    }
    let mut uses = Vec::new();
    for (at, app) in run.apps.list.iter().enumerate() {
        let Some(package) = (app.source == Source::Package)
            .then(|| repo.packages.get(app.folder.as_str()))
            .flatten()
        else {
            continue;
        };
        let from = StableName::of_path(&JS_APP, &app.folder).map_err(internal)?;
        for dep in package.runtime() {
            if let Some([other]) = by_name.get(dep.name.as_str()).map(Vec::as_slice)
                && *other != at
            {
                uses.push(UsesFact {
                    from: from.clone(),
                    target: UsesTarget::Part(
                        StableName::of_path(&JS_APP, &run.apps.list[*other].folder)
                            .map_err(internal)?,
                    ),
                    fact: FactKind::PackageDependency,
                    name: None,
                    place: Place::line(&package.path, dep.line),
                });
            }
        }
    }
    Ok(uses)
}

/// One entry for each crate, Go module and folder of the root with a code
/// file that is not left out and in no App: at its first file.
fn loose(repo: &Repo<'_>, run: &Run) -> Vec<NotLookedFor> {
    let mut first: BTreeMap<String, &str> = BTreeMap::new();
    let dropped = |path: &str| {
        run.dropped
            .iter()
            .any(|folder| crate::paths::at_or_below(folder, path))
    };
    for path in repo.files.iter().filter(|path| is_code(path)) {
        let key = match run.apps.owner(repo, path) {
            Owner::App(_) => continue,
            Owner::Crate(_) if dropped(path) => continue,
            Owner::Crate(folder) => {
                let place = leave::Place {
                    base: folder,
                    website: false,
                    configuration: repo.packages.contains_key(folder_of(path)),
                };
                if leave::by_path(path, place).is_some() {
                    continue;
                }
                format!("crate {folder}")
            }
            Owner::Loose => {
                if dropped(path)
                    || run
                        .plan
                        .get(path.as_str())
                        .is_none_or(|code| code.reason.is_some())
                {
                    continue;
                }
                let root = path.split_once('/').map_or(".", |(top, _)| top);
                format!("folder {root}")
            }
        };
        first.entry(key).or_insert(path);
    }
    first
        .into_values()
        .map(|path| entry(LOOSE, Some(Place::file(path))))
        .collect()
}

/// The left-out files of the Apps that no part owns: each left-out code
/// file but a configuration file in the App folder, and each file in a
/// folder that the App leaves out by its name (19b, D126).
fn not_owned(repo: &Repo<'_>, run: &Run) -> Vec<String> {
    let mut list: Vec<String> = run
        .status
        .left
        .iter()
        .filter(|(path, reason)| {
            let own = **reason == LeftOutReason::Configuration
                && matches!(run.apps.owner(repo, path), Owner::App(at) if folder_of(path) == run.apps.list[at].folder);
            !own
        })
        .map(|(path, _)| path.clone())
        .collect();
    for path in repo.files.iter().filter(|path| !is_code(path)) {
        if let Owner::App(at) = run.apps.owner(repo, path) {
            let app = &run.apps.list[at];
            let place = leave::Place {
                base: &app.folder,
                website: app.source == Source::Website,
                configuration: false,
            };
            if leave::by_folder(path, place).is_some() {
                list.push(path.clone());
            }
        }
    }
    list
}

#[cfg(test)]
mod tests {
    use super::within;

    #[test]
    fn the_files_over_the_limit_are_no_boxes_and_the_first_is_named() {
        let files = ["c.ts", "a.ts", "b.ts"].map(str::to_owned);
        let (kept, over) = within(files.clone().into_iter().collect(), 2);
        assert_eq!(kept.into_iter().collect::<Vec<_>>(), ["a.ts", "b.ts"]);
        assert_eq!(over.as_deref(), Some("c.ts"));
        assert_eq!(within(files.into_iter().collect(), 3).1, None);
    }
}
