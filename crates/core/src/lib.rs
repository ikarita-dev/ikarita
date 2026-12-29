//! From the facts of the readers to the map data, the levels, the change, the impact, the places and the pages of the committed map.

#![forbid(unsafe_code)]

mod addresses;
mod build;
mod calls;
mod change;
mod check;
mod code_text;
mod content;
mod describe;
mod differs;
mod entries;
mod error;
mod files;
mod flow;
mod folder_parts;
mod frameworks;
mod hash;
mod hosted;
#[cfg(any(test, feature = "reference"))]
pub mod impact;
mod join;
mod levels;
mod local;
mod merge;
mod neighbours;
mod not_looked_for;
mod not_read;
mod outside;
mod pages;
mod places;
mod reach;
mod request;
mod run;
mod runs;
mod sentence;
mod served;
mod services;
mod shown_at;
mod source;
mod touched;
mod tree;
mod unread;

use ikarita_model::{CommandRunner, Reader, Tree};

pub use build::{CoreMap, build_map};
pub use change::{
    BoxMark, Change, Counts, FolderChange, ItemChange, LevelChange, LineChange, Mark, NewOrRemoved,
    PartChange, PartChangeKind, change, comparable, made_levels, page_change, view_levels,
};
pub use code_text::{CommentReader, NoComments};
pub use content::{FileHash, PartContent};
pub use differs::{AddressChange, Addresses, ChangedFunction, Differs, Used, addresses, differs};
pub use entries::{
    DESCRIPTIONS, Entry, MOST_BYTES, code_hashes, entry_files, entry_text, put_entries, revision,
    says_current,
};
pub use error::CoreError;
pub use flow::{Flow, FlowPlaces, SharedPlace};
pub use frameworks::{ANOTHER, Answer, FRAMEWORKS, Framework, MapFact, columns};
pub use hash::file_hash_streamed;
pub use levels::{
    Band, FOLDER_PREFIX, Folder, Folders, Level, LevelFacts, LevelLine, LevelPicture, PathBox,
    PictureBox, PictureLine, RelationKey, folder_name, folders, home_open, is_folder, levels,
    page_home, page_levels, part_folder,
};
pub use neighbours::{Neighbour, Neighbours, neighbours};
pub use not_looked_for::{GENERAL as GENERAL_NOT_LOOKED_FOR, NO_REQUESTS, not_looked_for_texts};
pub use pages::{MapFile, PAGE_FORMAT, map_files, map_folder, page_paths, part_summary};
/// The rules of the places that the tests check (08b): only the tests use
/// them.
#[cfg(any(test, feature = "reference"))]
pub use places::checks as places_checks;
pub use places::{
    Arrow, BoxPlace, Decimal, Direction, FramePlace, GroupPlace, HeadPlace, LevelPlaces, LinePlace,
    OpenPlace, PathPlace, QuietPlace, QuietPlaces, RequestPlace, RowPlace, WordPlace, places,
};
pub use reach::{Reach, Reached, Runs, WayFile, WayFunction, WayUse, Ways};
pub use request::{Item, LineLook, Look, More, Request, Row as FrameRow};
pub use run::{ReaderFacts, run_readers};
pub use source::{DiskFiles, FileBytes, NotRead, ReadFile};
pub use touched::{Difference, Known, PartState, Points, Touched, TouchedPart, Url, touched};
pub use tree::{
    Entry as TreeEntry, EntryKind, PartTree, Reason, Row, Sign, Top, TopFolder, TreeFacts,
    TreeInput, tree_rows,
};

/// Makes the map data of a tree, as the command `map` does (07a): runs the
/// readers, then makes the map data from their facts and from the files
/// of the tree. `contents` gives the content of each file for the hashes
/// that the change compares; with none, `CoreMap::contents` is empty.
///
/// # Errors
///
/// See `run_readers` and `build_map`.
pub fn map_tree(
    tree: &Tree,
    readers: &[&dyn Reader],
    runner: &dyn CommandRunner,
    contents: Option<&dyn FileBytes>,
) -> Result<CoreMap, CoreError> {
    let tree = &without_map(tree);
    let facts = run_readers(tree, readers, runner)?;
    build_map(tree, facts, contents)
}

/// The tree without the committed map: its pages have the folders of the
/// parts, for example `resources/views/`, so a reader could take them for
/// the code (03a).
fn without_map(tree: &Tree) -> Tree {
    let folder = format!("{}/", map_folder());
    let files = tree.files.iter().filter(|path| !path.starts_with(&folder));
    Tree {
        root: tree.root.clone(),
        files: files.cloned().collect(),
        submodules: tree.submodules.clone(),
    }
}

#[cfg(test)]
mod tests;
