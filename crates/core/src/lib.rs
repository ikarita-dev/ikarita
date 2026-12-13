//! From the facts of the readers to the map data, the levels, the change, the impact, the places and the pages of the committed map.

#![forbid(unsafe_code)]

mod build;
mod check;
mod content;
mod describe;
mod error;
mod files;
mod hash;
mod join;
mod merge;
mod not_looked_for;
mod run;
mod sentence;
mod source;

use ikarita_model::{CommandRunner, Reader, Tree};

pub use build::{CoreMap, build_map};
pub use content::{FileHash, PartContent};
pub use error::CoreError;
pub use run::{ReaderFacts, run_readers};
pub use source::{DiskFiles, FileBytes};

/// Makes the map data of a tree, as the command `map` does (07a): runs the
/// readers, then makes the map data from their facts and from the files
/// of the tree on the disk.
///
/// # Errors
///
/// See `run_readers` and `build_map`.
pub fn map_tree(
    tree: &Tree,
    readers: &[&dyn Reader],
    runner: &dyn CommandRunner,
) -> Result<CoreMap, CoreError> {
    let facts = run_readers(tree, readers, runner)?;
    build_map(tree, facts, &DiskFiles::new(tree.root.clone()))
}

#[cfg(test)]
mod tests;
