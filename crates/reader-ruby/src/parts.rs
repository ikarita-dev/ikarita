//! The parts of the reader (27a, "The Apps"; 27b, "Folders and files",
//! "Descriptions"): each App, its folders between the App folder and a
//! kept code file, and each kept code file.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{
    Fact, FactName, Folder, LeftOutReason, PartFact, PartKind, Place, ReaderError, StableName, Text,
};

use crate::apps::{App, Source};
use crate::child::{Kind, RbFiles, Read};
use crate::describe::{self, entry_files, of_file};
use crate::keep::Plan;
use crate::kinds::{RUBY_APP, RUBY_FILE, RUBY_FOLDER};
use crate::paths::{at_or_below, file_name, folder_of, folders_below, in_folder};
use crate::run::Run;

/// The own files of an App in its folder, besides each file of `config/`
/// (27a).
const OWN: [&str; 4] = ["Gemfile", "Gemfile.lock", "Rakefile", ".ruby-version"];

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

/// The parts of the Apps, their folders and their kept files. `kept`
/// holds the kept files of each App in byte order, and `roots` the roots
/// of each App (27c).
pub(crate) fn parts(
    repo: &[String],
    run: &Run,
    kept: &[Vec<&str>],
    roots: &[Vec<String>],
    files: &mut RbFiles,
) -> Result<Vec<PartFact>, ReaderError> {
    let mut parts = Vec::new();
    for (at, app) in run.apps.list.iter().enumerate() {
        let app_name = name(&RUBY_APP, &app.folder)?;
        let rails = crate::word::is_rails(run.words[at].word);
        let mine = &kept[at];
        let set: BTreeSet<&str> = mine.iter().copied().collect();
        let description = |path: &str, files: &RbFiles| -> Option<Text> {
            let file = files.code(path)?;
            of_file(&roots[at], path, file).map(|doc| describe::text(path, &doc))
        };
        let mut folders: BTreeMap<String, StableName> = BTreeMap::new();
        for path in mine {
            let mut current = app.folder.clone();
            for piece in folders_below(&app.folder, path) {
                current = in_folder(&current, piece);
                if !folders.contains_key(&current) {
                    folders.insert(current.clone(), name(&RUBY_FOLDER, &current)?);
                }
            }
        }
        let parent_of = |path: &str| -> StableName {
            folders
                .get(folder_of(path))
                .cloned()
                .unwrap_or_else(|| app_name.clone())
        };
        for (path, folder_name) in &folders {
            let code = mine
                .iter()
                .find(|file| at_or_below(path, file))
                .copied()
                .unwrap_or(path);
            let mut part = PartFact::new(
                folder_name.clone(),
                &RUBY_FOLDER,
                file_name(path),
                Place::file(code),
            );
            part.parent = Some(parent_of(path));
            part.folder = Some(folder(path)?);
            if let Some(word) = rails
                .then(|| crate::rails::folder_word(&app.folder, path))
                .flatten()
            {
                word.clone_into(&mut part.word);
            }
            let namespace = format!("{path}.rb");
            if set.contains(namespace.as_str()) {
                part.doc_comment = description(&namespace, files);
            }
            parts.push(part);
        }
        for path in mine {
            let mut part = PartFact::new(
                name(&RUBY_FILE, path)?,
                &RUBY_FILE,
                file_name(path),
                Place::file(path),
            );
            part.parent = Some(parent_of(path));
            part.own_files = vec![(*path).to_owned()];
            part.doc_comment = description(path, files);
            parts.push(part);
        }
        let mut part = app_part(repo, run, at, app_name, files)?;
        let gem_name = run.apps.gemspec(at).and_then(|spec| spec.name.clone());
        let entries = entry_files(app, gem_name.as_deref(), app.source == Source::Program);
        if part.doc_comment.is_none() {
            part.doc_comment = entries
                .iter()
                .find(|path| set.contains(path.as_str()))
                .and_then(|path| description(path, files));
        }
        parts.push(part);
    }
    Ok(parts)
}

/// The part of one App.
fn app_part(
    repo: &[String],
    run: &Run,
    at: usize,
    app_name: StableName,
    files: &mut RbFiles,
) -> Result<PartFact, ReaderError> {
    let app: &App = &run.apps.list[at];
    let spec = run.apps.gemspec(at);
    let module = app.application.as_ref().and_then(|a| a.module.as_deref());
    // A gem has its name; another App the name of its folder. In the root
    // folder that is `.`: the map data never holds the name of the
    // repository (02a, "Sameness"), and the page shows it (D426, D427).
    let label = spec
        .and_then(|spec| spec.name.clone())
        .unwrap_or_else(|| file_name(&app.folder).to_owned());
    let code = app
        .gemspec
        .clone()
        .or_else(|| app.application.as_ref().map(|a| a.path.clone()))
        .or_else(|| app.rackup.clone())
        .or_else(|| app.gemfile.clone())
        .unwrap_or_else(|| in_folder(&app.folder, "Gemfile"));
    let words = &run.words[at];
    let mut part = PartFact::new(app_name, &RUBY_APP, &label, Place::file(&code));
    words.word.clone_into(&mut part.word);
    part.outputs.clone_from(&words.outputs);
    part.tags.clone_from(&words.tags);
    part.folder = Some(folder(&app.folder)?);
    // The module of the app goes on its card (D426).
    if let (Source::Rails, Some(module)) = (app.source, module) {
        part.facts.push(Fact {
            name: FactName::Module,
            value: module.to_owned(),
        });
    }
    let config = in_folder(&app.folder, "config");
    let mut own: BTreeSet<String> = OWN
        .iter()
        .map(|name| in_folder(&app.folder, name))
        .chain(app.gemspec.clone())
        .chain(app.rackup.clone())
        .filter(|path| repo.binary_search(path).is_ok())
        .collect();
    own.extend(
        repo.iter()
            .filter(|path| at_or_below(&config, path) && run.apps.owner(path) == Some(at))
            .cloned(),
    );
    part.own_files = own.into_iter().collect();
    let mut left: BTreeMap<LeftOutReason, u32> = BTreeMap::new();
    for code in run.plan.values().filter(|code| code.app == at) {
        if let Plan::Left(reason) = code.plan {
            *left.entry(reason).or_default() += 1;
        }
    }
    part.left_out = left.into_iter().collect();
    if let (Some(spec), Some(path)) = (spec, &app.gemspec) {
        part.manifest_description =
            spec.summary
                .as_ref()
                .or(spec.description.as_ref())
                .map(|field| Text {
                    text: field.text.clone(),
                    place: Place::line(path, field.line),
                    last_line: field.line,
                });
    }
    part.doc_comment = match app.source {
        Source::Rails => describe::of_rails(app, files),
        Source::Rack => match &app.rackup {
            Some(path) => match files.read(path, Kind::Code)? {
                Read::Code { file, .. } => file.doc.as_ref().map(|doc| describe::text(path, doc)),
                _ => None,
            },
            None => None,
        },
        _ => None,
    };
    Ok(part)
}
