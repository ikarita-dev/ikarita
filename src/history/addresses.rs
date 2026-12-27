//! The ways of the addresses at a commit (36b): the export of its tree, the readers of this tool on it, and the code of each function on a way. The map that the cache keeps (13a) has no ways.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::Path;

use ikarita_core::{Addresses, CoreMap, DiskFiles, addresses};
use ikarita_git::{Git, Source};

use crate::code_tree::CodeTree;
use crate::commands::code_map_of_tree;
use crate::comment_reader::TreeComments;
use crate::description_file::EntryFiles;
use crate::errors::ErrorMessage;
use crate::replies::Replies;

/// The ways of the addresses of a map, with the code under `root`; each
/// function of the files `whole` counts.
///
/// # Errors
///
/// The error of a file that cannot be read.
pub fn of_map(
    map: &CoreMap,
    (root, replies): (&Path, &Replies),
    whole: &BTreeSet<String>,
) -> Result<Addresses, ErrorMessage> {
    addresses(
        map,
        &DiskFiles::new(root.to_owned()),
        &TreeComments::new(root, replies),
        whole,
    )
    .map_err(|error| ErrorMessage::of_core(&error))
}

/// The map and the ways of the addresses at a commit; empty for a commit with nothing to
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
    whole: &BTreeSet<String>,
) -> Result<(CoreMap, Addresses), ErrorMessage> {
    let code = CodeTree::export(git, top, Source::Commit(commit))?;
    match code_map_of_tree(&code, path) {
        Ok(mut map) => {
            let (texts, _) = EntryFiles::load(&code.tree.root, &code.tree.files)?;
            texts.put_into(&mut map, &code)?;
            let ways = of_map(&map, (&code.tree.root, &code.replies()), whole)?;
            Ok((map, ways))
        }
        Err(error) if error.code == "nothing-to-map" => {
            Ok((super::old_map::empty().into_core(), Addresses::default()))
        }
        Err(error) => Err(error),
    }
}
