use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{
    Fact, FactName, Folder, LeftOutReason, PartFact, PartKind, Place, ReaderError, STATIC_FOLDER,
    StableName, Text,
};

use crate::apps::{PyFiles, is_own};
use crate::describe;
use crate::keep::Plan;
use crate::kinds::{PYTHON_APP, PYTHON_FILE, PYTHON_FOLDER, PYTHON_NOTEBOOK};
use crate::paths::{
    INIT, Repo, at_or_below, below, file_name, folder_of, folders_below, in_folder, is_notebook,
};
use crate::run::{Run, is_quiet};
use crate::statics::statics;
use crate::words::{DjangoFolders, table_bases, word_of, words};

/// The names of a manifest that say nothing (32a): then the folder gives
/// the label.
const EMPTY_NAMES: [&str; 2] = ["app", "project"];

/// The stable name of a part of a path, or an internal error.
pub(crate) fn name(kind: &PartKind, path: &str) -> Result<StableName, ReaderError> {
    StableName::of_path(kind, path).map_err(|error| ReaderError::Internal {
        message: format!("the stable name of {path}: {error}"),
    })
}

fn folder(path: &str) -> Result<Folder, ReaderError> {
    Folder::new(path).map_err(|error| ReaderError::Internal {
        message: error.to_string(),
    })
}

/// The parts of a run, and the part of each kept file: its own, or the
/// folder of a quiet `__init__.py`.
#[derive(Default)]
pub(crate) struct Parts {
    pub list: Vec<PartFact>,
    pub of_file: BTreeMap<String, StableName>,
    /// The Django apps of each App.
    pub django: Vec<DjangoFolders>,
    /// The base classes of the tables of each App.
    pub tables: Vec<BTreeSet<String>>,
}

/// The parts of the Apps, their folders, their kept files and their static
/// folders (32a, 32b). `kept` holds the kept files of each App, in byte
/// order.
pub(crate) fn parts(
    repo: &Repo<'_>,
    run: &Run,
    kept: &[Vec<&str>],
    files: &PyFiles,
) -> Result<Parts, ReaderError> {
    let mut parts = Parts::default();
    for (at, app) in run.apps.list.iter().enumerate() {
        let app_name = name(&PYTHON_APP, &app.folder)?;
        let django = DjangoFolders::new(run, at, &kept[at], files);
        let tables = table_bases(kept[at].iter().filter_map(|path| files.code(path)));
        let boxes: Vec<&str> = kept[at]
            .iter()
            .copied()
            .filter(|path| !is_quiet(files, path))
            .collect();
        // A served folder is one part, the static folder: it takes the
        // place of the folder part of its path (28a).
        let mut served = statics(repo, run, at, &kept[at], files, &django)?;
        let mut folders: BTreeMap<String, StableName> = BTreeMap::new();
        for part in &served {
            if let Some(found) = &part.folder {
                folders.insert(found.as_str().to_owned(), part.name.clone());
            }
        }
        // The files that need the folders above them: a box, and the first
        // file of a static folder.
        let inside: Vec<String> = boxes
            .iter()
            .map(|path| (*path).to_owned())
            .chain(served.iter().map(|part| part.code.path.clone()))
            .collect();
        for path in &inside {
            let mut current = app.folder.clone();
            for piece in folders_below(&app.folder, path) {
                current = in_folder(&current, piece);
                let in_static = served.iter().any(|part| {
                    part.folder
                        .as_ref()
                        .is_some_and(|f| f.as_str() != current && at_or_below(f.as_str(), &current))
                });
                if in_static && !boxes.contains(&path.as_str()) {
                    break;
                }
                if !folders.contains_key(&current) {
                    folders.insert(current.clone(), name(&PYTHON_FOLDER, &current)?);
                }
            }
        }
        let parent_of = |path: &str| -> StableName {
            folders
                .get(folder_of(path))
                .cloned()
                .unwrap_or_else(|| app_name.clone())
        };
        for part in &mut served {
            let parent = part.folder.as_ref().map(|f| parent_of(f.as_str()));
            part.parent = parent;
        }
        parts.list.append(&mut served);
        for (path, folder_name) in &folders {
            if folder_name.as_str().starts_with(STATIC_FOLDER.value) {
                continue;
            }
            let init = in_folder(path, INIT);
            let has_init = run.kept.contains(&init);
            let first = inside
                .iter()
                .find(|file| at_or_below(path, file))
                .map_or(path.as_str(), String::as_str);
            let place = if has_init { init.as_str() } else { first };
            let mut part = PartFact::new(
                folder_name.clone(),
                &PYTHON_FOLDER,
                file_name(path),
                Place::file(place),
            );
            part.parent = Some(parent_of(path));
            part.folder = Some(folder(path)?);
            if let Some(word) = word_of(path, &django, None, &tables) {
                word.clone_into(&mut part.word);
            }
            if has_init {
                part.doc_comment = files
                    .code(&init)
                    .and_then(|file| describe::of_module(&init, file));
                if is_quiet(files, &init) {
                    parts.of_file.insert(init.clone(), folder_name.clone());
                    part.own_files = vec![init];
                }
            }
            parts.list.push(part);
        }
        for path in &boxes {
            let kind = if is_notebook(path) {
                &PYTHON_NOTEBOOK
            } else {
                &PYTHON_FILE
            };
            let mut part =
                PartFact::new(name(kind, path)?, kind, file_name(path), Place::file(path));
            part.parent = Some(parent_of(path));
            part.own_files = vec![(*path).to_owned()];
            let file = files.code(path);
            part.doc_comment = file.and_then(|file| describe::of_file(path, file));
            if let Some(word) = word_of(path, &django, file, &tables) {
                word.clone_into(&mut part.word);
            }
            parts.of_file.insert((*path).to_owned(), part.name.clone());
            parts.list.push(part);
        }
        parts
            .list
            .push(app_part(repo, run, at, app_name, &kept[at], files)?);
        parts.django.push(django);
        parts.tables.push(tables);
    }
    Ok(parts)
}

/// The part of one App.
fn app_part(
    repo: &Repo<'_>,
    run: &Run,
    at: usize,
    app_name: StableName,
    kept: &[&str],
    files: &PyFiles,
) -> Result<PartFact, ReaderError> {
    let app = &run.apps.list[at];
    let manifest = run.apps.manifest(at);
    let code = manifest
        .map(|manifest| manifest.path.clone())
        .or_else(|| app.manage.first().cloned())
        .or_else(|| kept.first().map(|path| (*path).to_owned()))
        .unwrap_or_else(|| in_folder(&app.folder, "pyproject.toml"));
    let label = manifest
        .and_then(|manifest| manifest.name.as_deref())
        .filter(|name| !name.is_empty() && !EMPTY_NAMES.contains(name))
        .unwrap_or_else(|| file_name(&app.folder));
    let words = words(run, at, kept, files);
    let mut part = PartFact::new(app_name, &PYTHON_APP, label, Place::file(&code));
    words.word.clone_into(&mut part.word);
    part.outputs = words.outputs;
    part.tags = words.tags;
    part.folder = Some(folder(&app.folder)?);
    part.own_files = repo
        .files
        .iter()
        .filter(|path| run.apps.owner(path) == Some(at) && !run.kept.contains(*path))
        .filter(|path| is_own(path, below(&app.folder, path)))
        .cloned()
        .collect();
    let mut left: BTreeMap<LeftOutReason, u32> = BTreeMap::new();
    for code in run.plan.values().filter(|code| code.app == at) {
        if let Plan::Left(reason) = code.plan {
            *left.entry(reason).or_default() += 1;
        }
    }
    part.left_out = left.into_iter().collect();
    part.manifest_description = manifest.and_then(describe::of_manifest);
    part.doc_comment = app_doc(run, at, kept, files);
    Ok(part)
}

/// The docstring that describes an App: of its one top package; with no
/// manifest, of the file that starts it.
fn app_doc(run: &Run, at: usize, kept: &[&str], files: &PyFiles) -> Option<Text> {
    let app = &run.apps.list[at];
    let read = |path: &str| describe::of_module(path, files.code(path)?);
    if run.apps.manifest(at).is_none() {
        return ["app.py", "main.py", "__main__.py"]
            .iter()
            .map(|name| in_folder(&app.folder, name))
            .filter(|path| kept.contains(&path.as_str()))
            .find_map(|path| read(&path));
    }
    let mut tops: Vec<&str> = kept
        .iter()
        .copied()
        .filter(|path| {
            file_name(path) == INIT
                && !kept.contains(&in_folder(folder_of(folder_of(path)), INIT).as_str())
        })
        .collect();
    tops.retain(|path| folder_of(path) != app.folder);
    match tops.as_slice() {
        [one] => read(one),
        _ => None,
    }
}

/// The part of a static folder (28a, D617); the core gives it its files.
pub(crate) fn static_part(path: &str, first: &str, at: &str) -> Result<PartFact, ReaderError> {
    let mut part = PartFact::new(
        name(&STATIC_FOLDER, path)?,
        &STATIC_FOLDER,
        file_name(path),
        Place::file(first),
    );
    part.folder = Some(folder(path)?);
    part.facts = vec![Fact {
        name: FactName::ServedAt,
        value: at.to_owned(),
    }];
    Ok(part)
}
