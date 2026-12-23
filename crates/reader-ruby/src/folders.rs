//! The folders of a Ruby App that are not code (28a): the static folder `public` of a Rails app, and the paths that the kept files read.

use std::collections::BTreeMap;

use ikarita_model::{
    Fact, FactName, Folder, PartFact, Place, ReadFact, ReaderError, STATIC_FOLDER,
};

use crate::keep::{Plan, reason};
use crate::kinds::{RUBY_APP, RUBY_FILE};
use crate::parse::{RbFile, ReadStart};
use crate::parts::name;
use crate::paths::{file_name, folder_of, in_folder, join};
use crate::run::Run;
use crate::word::RAILS_APP;

/// The folder that a Rails app serves as it is.
pub(crate) const STATIC: &str = "public";

/// The files of the sorted list below a folder.
fn below<'a>(repo: &'a [String], folder: &str) -> impl Iterator<Item = &'a String> {
    let start = format!("{folder}/");
    let from = repo.partition_point(|path| *path < start);
    repo[from..]
        .iter()
        .take_while(move |path| path.starts_with(&start))
}

/// The static folder of each Rails app with a file in it that is not
/// hidden (28a, D504); the core gives the part its files.
pub(crate) fn static_folders(repo: &[String], run: &Run) -> Result<Vec<PartFact>, ReaderError> {
    let mut parts = Vec::new();
    for (at, app) in run.apps.list.iter().enumerate() {
        if run.words[at].word != RAILS_APP {
            continue;
        }
        let path = in_folder(&app.folder, STATIC);
        let first = below(repo, &path)
            .find(|file| !file_name(file).starts_with('.') && run.apps.owner(file) == Some(at));
        let Some(first) = first else {
            continue;
        };
        let mut part = PartFact::new(
            name(&STATIC_FOLDER, &path)?,
            &STATIC_FOLDER,
            STATIC,
            Place::file(first),
        );
        part.parent = Some(name(&RUBY_APP, &app.folder)?);
        part.folder = Folder::new(&path).ok();
        part.facts = vec![Fact {
            name: FactName::ServedAt,
            value: "/".to_owned(),
        }];
        parts.push(part);
    }
    Ok(parts)
}

/// The paths that one kept file of the App `at` reads, from the root of the
/// repository, each at its lowest line. A path that leaves the repository,
/// or that is in a folder that the map leaves out (27b), gives nothing.
pub(crate) fn reads(
    repo: &[String],
    run: &Run,
    at: usize,
    path: &str,
    file: &RbFile,
) -> Result<Vec<ReadFact>, ReaderError> {
    let mut lowest: BTreeMap<(String, bool), u32> = BTreeMap::new();
    for read in &file.reads {
        let start = match read.start {
            ReadStart::App => run.apps.list[at].folder.as_str(),
            ReadStart::File => folder_of(path),
        };
        let Some(found) = join(start, &read.path) else {
            continue;
        };
        let inside = if below(repo, &found).next().is_some() {
            in_folder(&found, "x")
        } else {
            found.clone()
        };
        let (folder, word) = match run.apps.owner(&inside) {
            Some(at) => (run.apps.list[at].folder.as_str(), run.words[at].word),
            None => (".", ""),
        };
        if matches!(reason(folder, &inside, word, &[]), Plan::Left(_)) {
            continue;
        }
        let line = lowest.entry((found, read.open)).or_insert(read.line);
        *line = (*line).min(read.line);
    }
    let from = name(&RUBY_FILE, path)?;
    Ok(lowest
        .into_iter()
        .map(|((found, open), line)| ReadFact {
            from: from.clone(),
            path: found,
            open,
            place: Place::line(path, line),
        })
        .collect())
}
