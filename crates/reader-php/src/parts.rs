use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{
    Fact, FactName, Folder, LeftOutReason, PartFact, PartKind, Place, ReaderError, STATIC_FOLDER,
    StableName, Text,
};

use crate::apps::{App, Source};
use crate::child::PhpFiles;
use crate::describe;
use crate::frameworks::folder_word;
use crate::keep::{Plan, is_built};
use crate::kinds::{PHP_APP, PHP_FILE, PHP_FOLDER};
use crate::paths::{at_or_below, below, file_name, folder_of, folders_below, in_folder};
use crate::run::Run;
use crate::word::words;

/// The own files of an App in its folder, besides each file of the folders
/// of `OWN_FOLDERS` (31a).
const OWN: [&str; 6] = [
    "composer.json",
    "composer.lock",
    "symfony.lock",
    "artisan",
    "importmap.php",
    "bin/console",
];
const OWN_FOLDERS: [&str; 3] = ["config", "routes", "bootstrap"];

/// The stable name of a part of a path, or an internal error.
pub(crate) fn name(kind: &PartKind, path: &str) -> Result<StableName, ReaderError> {
    StableName::of_path(kind, path).map_err(|error| ReaderError::Internal {
        message: format!("the stable name of {path}: {error}"),
    })
}

pub(crate) fn folder(path: &str) -> Result<Folder, ReaderError> {
    Folder::new(path).map_err(|error| ReaderError::Internal {
        message: error.to_string(),
    })
}

/// The parts of the Apps, their folders, their kept files and their static
/// folders (31a, 31b). `kept` holds the kept files of each App, in byte
/// order.
pub(crate) fn parts(
    repo: &[String],
    run: &Run,
    kept: &[Vec<&str>],
    files: &PhpFiles,
) -> Result<Vec<PartFact>, ReaderError> {
    let mut parts = Vec::new();
    for (at, app) in run.apps.list.iter().enumerate() {
        let app_name = name(&PHP_APP, &app.folder)?;
        let mine: BTreeSet<&str> = kept[at].iter().copied().collect();
        let description =
            |path: &str| -> Option<Text> { describe::of_file(path, files.code(path)?) };
        // A served folder is one part, the static folder: it takes the
        // place of the folder part of its path (28a).
        let mut statics = static_folder(repo, run, at)?;
        let mut folders: BTreeMap<String, StableName> = BTreeMap::new();
        for path in &mine {
            let mut current = app.folder.clone();
            for piece in folders_below(&app.folder, path) {
                current = in_folder(&current, piece);
                if !folders.contains_key(&current) {
                    let kind = match &statics {
                        Some(part)
                            if part.folder.as_ref().is_some_and(|f| f.as_str() == current) =>
                        {
                            &STATIC_FOLDER
                        }
                        _ => &PHP_FOLDER,
                    };
                    folders.insert(current.clone(), name(kind, &current)?);
                }
            }
        }
        let parent_of = |path: &str| -> StableName {
            folders
                .get(folder_of(path))
                .cloned()
                .unwrap_or_else(|| app_name.clone())
        };
        if let Some(part) = &mut statics {
            let parent = part
                .folder
                .as_ref()
                .map(|folder| parent_of(folder.as_str()));
            part.parent = parent;
        }
        parts.extend(statics);
        for (path, folder_name) in &folders {
            if folder_name.as_str().starts_with(STATIC_FOLDER.value) {
                continue;
            }
            let first = mine
                .iter()
                .find(|file| at_or_below(path, file))
                .copied()
                .unwrap_or(path);
            let mut part = PartFact::new(
                folder_name.clone(),
                &PHP_FOLDER,
                file_name(path),
                Place::file(first),
            );
            part.parent = Some(parent_of(path));
            part.folder = Some(folder(path)?);
            if let Some(word) = folder_word(app, path) {
                word.clone_into(&mut part.word);
            }
            let beside = format!("{path}.php");
            if mine.contains(beside.as_str()) {
                part.doc_comment = description(&beside);
            }
            parts.push(part);
        }
        for path in &mine {
            let mut part = PartFact::new(
                name(&PHP_FILE, path)?,
                &PHP_FILE,
                file_name(path),
                Place::file(path),
            );
            part.parent = Some(parent_of(path));
            part.own_files = vec![(*path).to_owned()];
            part.doc_comment = description(path);
            parts.push(part);
        }
        let mut part = app_part(repo, run, at, app_name)?;
        if app.manifest.is_none() {
            part.doc_comment = app.index.as_deref().and_then(description);
        }
        parts.push(part);
    }
    Ok(parts)
}

/// The label of an App (31a, "The Apps").
fn label(run: &Run, at: usize) -> String {
    let app = &run.apps.list[at];
    let own = run.apps.composer(at).and_then(describe::own_name);
    match own {
        Some(name) if app.source == Source::Package => name.to_owned(),
        Some(name) => name.rsplit('/').next().unwrap_or(name).to_owned(),
        None => file_name(&app.folder).to_owned(),
    }
}

/// The part of one App.
fn app_part(
    repo: &[String],
    run: &Run,
    at: usize,
    app_name: StableName,
) -> Result<PartFact, ReaderError> {
    let app: &App = &run.apps.list[at];
    let code = app
        .manifest
        .clone()
        .or_else(|| app.index.clone())
        .unwrap_or_else(|| in_folder(&app.folder, "composer.json"));
    let words = words(&run.apps, at);
    let mut part = PartFact::new(app_name, &PHP_APP, &label(run, at), Place::file(&code));
    words.word.clone_into(&mut part.word);
    part.outputs = vec![words.output];
    part.tags = words.tags;
    part.folder = Some(folder(&app.folder)?);
    part.own_files = repo
        .iter()
        .filter(|path| run.apps.owner(path) == Some(at) && !run.kept.contains(*path))
        .filter(|path| {
            let inside = below(&app.folder, path);
            OWN.contains(&inside)
                || inside.starts_with("bin/cake")
                || (app.manifest.is_some()
                    && OWN_FOLDERS
                        .iter()
                        .any(|folder| at_or_below(folder, inside) && *folder != inside))
        })
        .cloned()
        .collect();
    let mut left: BTreeMap<LeftOutReason, u32> = BTreeMap::new();
    for code in run.plan.values().filter(|code| code.app == at) {
        if let Plan::Left(reason) = code.plan {
            *left.entry(reason).or_default() += 1;
        }
    }
    part.left_out = left.into_iter().collect();
    part.manifest_description = run.apps.composer(at).and_then(describe::of_manifest);
    Ok(part)
}

/// The static folder of an App with a file in it that counts (28a, 31b
/// D561); the core gives the part its files.
fn static_folder(repo: &[String], run: &Run, at: usize) -> Result<Option<PartFact>, ReaderError> {
    let app = &run.apps.list[at];
    let Some(path) = app.web.as_deref() else {
        return Ok(None);
    };
    let first = repo.iter().find(|file| {
        at_or_below(path, file)
            && !file_name(file).starts_with('.')
            && run.apps.owner(file) == Some(at)
            && !is_built(app, file)
            && run
                .plan
                .get(*file)
                .is_none_or(|code| code.plan == Plan::Kept)
    });
    let Some(first) = first else {
        return Ok(None);
    };
    let mut part = PartFact::new(
        name(&STATIC_FOLDER, path)?,
        &STATIC_FOLDER,
        file_name(path),
        Place::file(first),
    );
    part.folder = Some(folder(path)?);
    part.facts = vec![Fact {
        name: FactName::ServedAt,
        value: "/".to_owned(),
    }];
    Ok(Some(part))
}
