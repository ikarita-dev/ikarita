//! The Rust reader: crates, modules, relations and patterns of a Rust repository.

#![forbid(unsafe_code)]

mod attrs;
mod candidates;
mod crates;
mod docs;
mod entries;
mod manifest;
mod merge;
mod parts;
mod resolve;
mod scan;
mod source;
mod stack;
mod walk;
mod workspaces;

use std::collections::BTreeSet;

use ikarita_model::{CommandRunner, Facts, NameError, ReaderError, ReaderId, Tree};

use crate::entries::fixed_entries;
use crate::parts::{TreeFiles, add_crate};
use crate::source::Sources;
use crate::stack::on_large_stack;
use crate::workspaces::{Paths, workspaces};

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
        let set: BTreeSet<String> = tree.files.iter().cloned().collect();
        // The reader reads only the files of the list (03a).
        let read = |path: &str| {
            set.contains(path)
                .then(|| std::fs::read_to_string(tree.root.join(path)).ok())
                .flatten()
        };
        let paths = Paths::new(&tree.root);
        let (kept, entries) = workspaces(tree, run, &paths, &candidates, &read)?;
        let found = crates::crates(&kept, &candidates, &paths);
        let keys = crates::keys(&found).map_err(internal)?;
        let files = TreeFiles {
            set: &set,
            read: &read,
        };
        let mut facts = Facts {
            not_looked_for: entries,
            ..Facts::default()
        };
        facts.not_looked_for.extend(fixed_entries(&found));
        // The parse and the walk of the Rust files run on a large stack.
        let parts = on_large_stack(|| {
            let mut sources = Sources::new(tree.root.clone());
            let mut facts = Facts::default();
            for item in &found {
                if let Some(key) = keys.get(&item.manifest) {
                    add_crate(item, key, &files, &mut sources, &mut facts)?;
                }
            }
            Ok(facts)
        })?
        .map_err(internal)?;
        facts.parts = parts.parts;
        facts.uses = parts.uses;
        facts.not_owned = parts.not_owned;
        facts.not_looked_for.extend(parts.not_looked_for);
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
