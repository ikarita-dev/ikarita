use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{CodeFiles, ReaderError};

use crate::keep::by_folder;
use crate::manifest::{self, Manifest, Pyproject, is_development};
use crate::parse::PyParser;
use crate::paths::{Repo, at_or_below, file_name, folder_of, folders_below, in_folder, upward};

mod signs;

use signs::{is_data_of_a_crate, manages, scripts};

pub(crate) type PyFiles = CodeFiles<PyParser>;

/// The step that found an App (32a, "The Apps").
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Source {
    /// A `pyproject.toml`, a `setup.cfg` or a `setup.py`.
    Project,
    /// A `requirements.txt` or a `Pipfile`.
    List,
    /// A `manage.py` with no manifest.
    Django,
    /// A folder of scripts with no manifest of any language.
    Scripts,
    /// A program beside another language.
    Program,
}

/// One App.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct App {
    pub folder: String,
    pub source: Source,
    /// The `manage.py` of its Django projects.
    pub manage: Vec<String>,
    /// For a project that builds Rust code, the folders and files of its
    /// module: only they are its code (32a, D613).
    pub only: Option<Vec<String>>,
}

/// The Apps of a run, and the owner of a path.
#[derive(Clone, Debug, Default)]
pub(crate) struct Apps {
    pub list: Vec<App>,
    by_folder: HashMap<String, usize>,
    /// The manifests of each folder that has one.
    pub manifests: BTreeMap<String, Manifest>,
    pub unreadable: Vec<String>,
}

impl Apps {
    /// The Apps of the list, with the manifests of `other`.
    pub(crate) fn with(list: Vec<App>, other: &Apps) -> Self {
        Apps {
            by_folder: list
                .iter()
                .enumerate()
                .map(|(at, app)| (app.folder.clone(), at))
                .collect(),
            list,
            manifests: other.manifests.clone(),
            unreadable: other.unreadable.clone(),
        }
    }

    /// The App with the deepest App folder that contains the path.
    pub(crate) fn owner(&self, path: &str) -> Option<usize> {
        upward(folder_of(path)).find_map(|folder| self.by_folder.get(folder).copied())
    }

    pub(crate) fn manifest(&self, at: usize) -> Option<&Manifest> {
        let app = &self.list[at];
        self.manifests
            .get(&app.folder)
            .filter(|_| matches!(app.source, Source::Project | Source::List))
    }
}

/// The text of a manifest; `None` for one that is no UTF-8 or too large.
pub(super) fn text_of(files: &PyFiles, path: &str) -> Result<Option<String>, ReaderError> {
    let bytes = files.bytes(path, manifest::LIMIT)?;
    Ok((bytes.len() <= manifest::LIMIT)
        .then(|| String::from_utf8(bytes).ok())
        .flatten())
}

/// The Apps of a repository, before the rule of the empty App.
///
/// # Errors
///
/// `ReadFailed` when a manifest cannot be read from the disk.
pub(crate) fn find(repo: &Repo<'_>, files: &mut PyFiles) -> Result<Apps, ReaderError> {
    let mut apps = Apps::default();
    let clean = |path: &&String| by_folder(repo, ".", path).is_none();
    let mut projects: BTreeSet<String> = BTreeSet::new();
    let named = |name: &'static str| {
        repo.files
            .iter()
            .filter(move |path| file_name(path) == name)
            .filter(clean)
    };
    let mut lists: BTreeSet<&str> = BTreeSet::new();
    for path in named("pyproject.toml") {
        let text = text_of(files, path)?;
        match text.map(|text| manifest::pyproject(path, &text)) {
            Some(Pyproject::Project(found)) => {
                let folder = folder_of(path);
                if found.maturin.is_none() && is_data_of_a_crate(repo, files, folder)? {
                    continue;
                }
                projects.insert(folder.to_owned());
                apps.manifests.insert(folder.to_owned(), *found);
            }
            Some(Pyproject::Tools) => {}
            Some(Pyproject::Unreadable) | None => apps.unreadable.push(path.clone()),
        }
    }
    for path in named("setup.cfg") {
        let Some(text) = text_of(files, path)? else {
            continue;
        };
        if let Some(found) = manifest::setup_cfg(path, &text) {
            let folder = folder_of(path).to_owned();
            match apps.manifests.get_mut(&folder) {
                Some(manifest) => merge(manifest, found),
                None => {
                    apps.manifests.insert(folder.clone(), found);
                }
            }
            projects.insert(folder);
        }
    }
    // A `setup.py` in the middle of an app can be a module of it: only the
    // call of setuptools makes it a manifest.
    let setups: Vec<String> = named("setup.py").cloned().collect();
    files.read_all(&setups)?;
    for path in &setups {
        let Some(setup) = files.code(path).and_then(|file| file.setup.as_ref()) else {
            continue;
        };
        let folder = folder_of(path).to_owned();
        apps.manifests
            .entry(folder.clone())
            .or_insert_with(|| Manifest {
                path: path.clone(),
                ..Manifest::default()
            })
            .add_setup(path, setup);
        projects.insert(folder);
    }
    for path in named("requirements.txt").chain(named("Pipfile")) {
        let folder = folder_of(path);
        let above = upward(folder).any(|folder| projects.contains(folder));
        let empty = |manifest: &Manifest| manifest.dynamic || manifest.requires.is_empty();
        if above && !apps.manifests.get(folder).is_some_and(empty) {
            continue;
        }
        let found = if file_name(path) == "Pipfile" {
            text_of(files, path)?.and_then(|text| manifest::pipfile(path, &text))
        } else {
            let read = |path: &str| -> Result<Option<String>, ReaderError> {
                if repo.has(path) {
                    text_of(files, path)
                } else {
                    Ok(None)
                }
            };
            Some(manifest::requirements(path, read)?)
        };
        let Some(found) = found else {
            apps.unreadable.push(path.clone());
            continue;
        };
        match apps.manifests.get_mut(folder) {
            Some(manifest) => {
                manifest.requires.extend(found.requires);
                manifest.locals.extend(found.locals);
            }
            None => {
                apps.manifests.insert(folder.to_owned(), found);
                lists.insert(folder);
            }
        }
    }
    let manages = manages(repo, files)?;
    let mut list: Vec<App> = projects
        .iter()
        .map(|folder| (folder.as_str(), Source::Project))
        .chain(highest(&lists).map(|folder| (folder, Source::List)))
        .map(|(folder, source)| app(repo, &apps, folder, source))
        .collect();
    let covered =
        |list: &[App], folder: &str| list.iter().any(|app| at_or_below(&app.folder, folder));
    // Two Django projects below one list of packages are two Apps.
    let folders: BTreeSet<&str> = manages.iter().map(|path| folder_of(path)).collect();
    let mut django: Vec<App> = Vec::new();
    for folder in highest(&folders) {
        let list_above = list
            .iter()
            .filter(|app| app.source == Source::List && at_or_below(&app.folder, folder))
            .max_by_key(|app| app.folder.len());
        let several = list_above.is_some_and(|app| {
            folders
                .iter()
                .filter(|other| at_or_below(&app.folder, other))
                .count()
                > 1
        });
        if !covered(&list, folder) || (several && list_above.is_some_and(|a| a.folder != folder)) {
            django.push(app(repo, &apps, folder, Source::Django));
        }
    }
    list.extend(django);
    let more = scripts(repo, files, &list)?;
    list.extend(more);
    list.sort_by(|a, b| a.folder.cmp(&b.folder));
    let mut found = Apps::with(list, &apps);
    for path in manages {
        if let Some(at) = found.owner(&path) {
            found.list[at].manage.push(path);
        }
    }
    Ok(found)
}

/// Takes from an older manifest what the new one of its folder does not
/// have.
fn merge(manifest: &mut Manifest, other: Manifest) {
    manifest.package |= other.package;
    manifest.scripts.extend(other.scripts);
    manifest.name = manifest.name.take().or(other.name);
    manifest.description = manifest.description.take().or(other.description);
    if manifest.requires.is_empty() {
        manifest.requires = other.requires;
    }
    for root in other.roots {
        if !manifest.roots.contains(&root) {
            manifest.roots.push(root);
        }
    }
}

/// The folders of a set that are below no other one of it.
pub(super) fn highest<'f>(folders: &'f BTreeSet<&'f str>) -> impl Iterator<Item = &'f str> {
    folders
        .iter()
        .copied()
        .filter(|folder| !upward(folder).skip(1).any(|above| folders.contains(above)))
}

pub(super) fn app(repo: &Repo<'_>, apps: &Apps, folder: &str, source: Source) -> App {
    let manifest = apps.manifests.get(folder);
    let only = manifest
        .and_then(|manifest| Some((manifest, manifest.maturin.as_ref()?)))
        .map(|(manifest, (python, module))| {
            if let Some(python) = python {
                return vec![python.clone()];
            }
            let name = module.clone().or_else(|| manifest.name.clone());
            let name = name.unwrap_or_default().replace('-', "_");
            let first = name.split('.').next().unwrap_or_default();
            ["python", "src", ""]
                .iter()
                .map(|above| match *above {
                    "" => in_folder(folder, first),
                    above => in_folder(&in_folder(folder, above), first),
                })
                .find(|module| repo.has_python(module))
                .into_iter()
                .collect()
        });
    App {
        folder: folder.to_owned(),
        source,
        manage: Vec::new(),
        only,
    }
}

/// True for a manifest of the developers, for example
/// `requirements-dev.txt`: an own file of the App.
pub(crate) fn is_own(path: &str, inside: &str) -> bool {
    let name = file_name(path);
    let list = name.ends_with(".txt")
        && (name.starts_with("requirements")
            || folders_below(".", inside).last() == Some(&"requirements")
            || is_development(name));
    list || matches!(
        name,
        "pyproject.toml"
            | "setup.py"
            | "setup.cfg"
            | "Pipfile"
            | "Pipfile.lock"
            | "poetry.lock"
            | "uv.lock"
            | "pdm.lock"
            | "alembic.ini"
            | ".python-version"
            | "manage.py"
    )
}

#[cfg(test)]
mod tests;
