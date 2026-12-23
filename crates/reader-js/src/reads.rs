//! The paths that the kept files read, from the root of the repository (28a, "How a reader finds a content folder"): the core finds the folder of each one.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{FOLDER_NOT_FIXED, NotLookedFor, Place, ReadFact, ReaderError, StableName};

use crate::apps::{Owner, Source};
use crate::child::Read;
use crate::entries::entry;
use crate::kinds::JS_FILE;
use crate::leave;
use crate::paths::{folder_of, in_folder, join};
use crate::read_calls::Start;
use crate::run::Run;
use crate::scan::Repo;

/// The reads of the kept files, and one entry for each file with a path
/// that is not a fixed text.
pub(crate) fn reads(
    repo: &Repo<'_>,
    run: &Run,
    kept: &BTreeSet<String>,
) -> Result<(Vec<ReadFact>, Vec<NotLookedFor>), ReaderError> {
    let mut facts = Vec::new();
    let mut entries = Vec::new();
    for path in kept {
        let (Owner::App(at), Some(Read::File { file, .. })) =
            (run.apps.owner(repo, path), run.reads.get(path))
        else {
            continue;
        };
        if let Some(line) = file.read_dynamic {
            entries.push(entry(FOLDER_NOT_FIXED, Some(Place::line(path, line))));
        }
        if file.reads.is_empty() {
            continue;
        }
        let mut lowest: BTreeMap<(String, bool), u32> = BTreeMap::new();
        for read in &file.reads {
            let start = match read.start {
                Start::App => run.apps.list[at].folder.as_str(),
                Start::File => folder_of(path),
            };
            // A path that leaves the repository gives nothing.
            let Some(found) = join(start, &read.path) else {
                continue;
            };
            if is_left_out(repo, run, &found) {
                continue;
            }
            let line = lowest.entry((found, read.open)).or_insert(read.line);
            *line = (*line).min(read.line);
        }
        let from = StableName::of_path(&JS_FILE, path).map_err(|error| ReaderError::Internal {
            message: error.to_string(),
        })?;
        facts.extend(lowest.into_iter().map(|((found, open), line)| ReadFact {
            from: from.clone(),
            path: found,
            open,
            place: Place::line(path, line),
        }));
    }
    Ok((facts, entries))
}

/// True for a path in a folder that the map leaves out (19b): tests, built
/// output, third-party code.
fn is_left_out(repo: &Repo<'_>, run: &Run, path: &str) -> bool {
    let file = if repo.has_folder(path) {
        in_folder(path, "x")
    } else {
        path.to_owned()
    };
    let (base, website) = match run.apps.owner(repo, &file) {
        Owner::App(at) => {
            let app = &run.apps.list[at];
            (app.folder.as_str(), app.source == Source::Website)
        }
        _ => (".", false),
    };
    let place = leave::Place {
        base,
        website,
        configuration: false,
    };
    leave::by_folder(&file, place).is_some()
}
