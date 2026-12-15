//! The map of a tree written into the map folder of the working folder,
//! for the hook (11a, "The map of the index", step 4): the safety rule of
//! 09a, with the files of the index as the files of the folder.

use std::path::Path;

use ikarita_core::{MapFile, map_folder};
use ikarita_model::{Map, Tree};

use crate::commands::{Run, map_of_tree};
use crate::compare::{Action, plan};
use crate::errors::ErrorMessage;
use crate::folder::{listed, on_disk};
use crate::messages::{foreign_file, map_folder_blocked, of_git, write_failed};
use crate::repository::Repository;
use crate::write::write;

/// The map files of a run, the action of each file of the folder, and
/// the map.
pub type Written = (Vec<MapFile>, Vec<(String, Action)>, Map);

/// Makes the map of the tree with the version `stamp` (11c, "The
/// builds"), writes its map files into the map folder, and gives the map
/// files, the action of each file and the map.
///
/// # Errors
///
/// The error of `map` in the same case: a reader error, a blocked folder,
/// a write that fails, or a git error.
pub fn map_into_folder(
    run: &mut Run,
    repository: &Repository,
    tree: &Tree,
    stamp: &str,
) -> Result<Written, ErrorMessage> {
    let (made, files) = map_of_tree(tree, run, stamp)?;
    let root: &Path = &repository.root;
    let folder = map_folder();
    let index_paths = repository
        .git()
        .index_paths(root, None, &folder)
        .map_err(|error| of_git(&error))?;
    let listed = listed(root, &index_paths);
    let disk = on_disk(root).map_err(|error| write_failed(&folder, &error))?;
    let gitlinks = repository.gitlinks_in_docs()?;
    let plan = plan(root, &files, &listed, &disk, &gitlinks)
        .map_err(|blocked| map_folder_blocked(&blocked))?;
    for path in &plan.foreign {
        run.output.warning(foreign_file(path));
    }
    write(root, &plan)?;
    Ok((files, plan.actions, made.map))
}
