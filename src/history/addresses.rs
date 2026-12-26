//! The ways of the addresses at a commit (36b): the export of its tree, the readers of this tool on it, and the code of each function on a way. The map that the cache keeps (13a) has no ways.

use std::ffi::OsString;
use std::path::Path;

use ikarita_core::{Addresses, CoreMap, DiskFiles, addresses};
use ikarita_git::{Git, Source};
use ikarita_model::Tree;

use crate::commands::code_map_of_tree;
use crate::comment_reader::TreeComments;
use crate::errors::ErrorMessage;
use crate::messages::of_git;

/// The ways of the addresses of a map, with the code under `root`.
///
/// # Errors
///
/// The error of a file that cannot be read.
pub fn of_map(map: &CoreMap, root: &Path) -> Result<Addresses, ErrorMessage> {
    addresses(
        map,
        &DiskFiles::new(root.to_owned()),
        &TreeComments::new(root),
    )
    .map_err(|error| ErrorMessage::of_core(&error))
}

/// The ways of the addresses at a commit; none for a commit with nothing to
/// map.
///
/// # Errors
///
/// The error of the export, of a reader or of the core.
pub(super) fn of_commit(
    git: &Git,
    top: &Path,
    path: Option<OsString>,
    commit: &str,
) -> Result<Addresses, ErrorMessage> {
    let export = git
        .export(top, Source::Commit(commit))
        .map_err(|error| of_git(&error))?;
    let tree = Tree {
        root: export.tree.clone(),
        files: export.files.clone(),
    };
    match code_map_of_tree(&tree, path) {
        Ok(map) => of_map(&map, &tree.root),
        Err(error) if error.code == "nothing-to-map" => Ok(Addresses::default()),
        Err(error) => Err(error),
    }
}
