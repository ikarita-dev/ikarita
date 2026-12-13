//! The Rust reader: crates, modules, relations and patterns of a Rust repository.

#![forbid(unsafe_code)]

mod attrs;
mod candidates;
mod crates;
mod docs;
mod manifest;
mod merge;
mod parts;
mod resolve;
mod scan;
mod source;
mod walk;
mod workspaces;

use std::collections::BTreeSet;

use ikarita_model::{
    CommandRunner, Facts, NameError, NotLookedFor, Place, ReaderError, ReaderId, Tree,
};

use crate::parts::{TreeFiles, add_crate};
use crate::source::Sources;
use crate::workspaces::{Paths, workspaces};

/// The entry for each Rust file that `syn` cannot parse (03a, 04b).
const SYNTAX_ERROR: &str = "files with a syntax error";

/// The Rust reader (04a–04d): the crates of the Cargo packages of the
/// tree, and their modules.
#[derive(Clone, Copy, Debug, Default)]
pub struct RustReader;

impl ikarita_model::Reader for RustReader {
    fn id(&self) -> ReaderId {
        ReaderId::Rust
    }

    fn recognises(&self, files: &[String]) -> bool {
        !candidates::candidates(files).is_empty()
    }

    fn read(&self, tree: &Tree, run: &dyn CommandRunner) -> Result<Facts, ReaderError> {
        let candidates = candidates::candidates(&tree.files);
        if candidates.is_empty() {
            return Ok(Facts::default());
        }
        let paths = Paths::new(&tree.root);
        let (kept, entries) = workspaces(tree, run, &paths, &candidates)?;
        let found = crates::crates(&kept, &candidates, &paths);
        let keys = crates::keys(&found).map_err(internal)?;
        let set: BTreeSet<String> = tree.files.iter().cloned().collect();
        let read = |path: &str| std::fs::read_to_string(tree.root.join(path)).ok();
        let files = TreeFiles {
            list: &tree.files,
            set: &set,
            read: &read,
        };
        let mut sources = Sources::new(tree.root.clone());
        let mut facts = Facts {
            not_looked_for: entries,
            ..Facts::default()
        };
        for item in &found {
            let Some(key) = keys.get(&item.manifest) else {
                continue;
            };
            add_crate(item, key, &files, &mut sources, &mut facts).map_err(internal)?;
        }
        facts.not_looked_for.extend(
            sources
                .syntax_errors()
                .into_iter()
                .map(|path| NotLookedFor {
                    text: SYNTAX_ERROR.to_owned(),
                    place: Some(Place::file(&path)),
                }),
        );
        facts.sort();
        facts.check_unique_names()?;
        Ok(facts)
    }
}

fn internal(error: NameError) -> ReaderError {
    ReaderError::Internal {
        message: format!("the Rust reader made a stable name that is not valid: {error}"),
    }
}
