//! The list "Parts" (12d, 33a): the tree of the folders and files of the
//! repository as an editor shows it, the row of each part, and the reason
//! of each folder and file with no box. The core keeps what the list needs
//! beside the map data (`TreeFacts`), so the map data does not change
//! (D751); `tree_rows` makes the rows for the page.

mod entries;
mod homes;
mod reasons;
mod rows;
mod sums;
mod tops;
mod words;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{LeftOutReason, StableName};

pub use entries::{Entry, EntryKind, Sign};
pub(crate) use reasons::facts;
pub use rows::{TreeInput, tree_rows};
pub use tops::{Top, TopFolder};

/// What the list needs of one tree, beside its map data.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeFacts {
    /// The folder of each part that has one, from the root; `.` is the
    /// root folder.
    pub folders: BTreeMap<StableName, String>,
    /// Why each file has no box of its own.
    pub reasons: BTreeMap<String, Reason>,
}

/// Why a file has no box of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// A reader leaves it out (D203).
    Left(LeftOutReason),
    /// It belongs to this part.
    PartOf(StableName),
    /// What the file is, by its name: no reader makes a part of it.
    Kind(&'static str),
    /// Code of this language, which no reader reads (D209).
    NotRead(&'static str),
}

/// The rows of the list, in the order of the page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PartTree {
    /// The reasons that the rows name, by their position.
    pub words: Vec<String>,
    /// The rows of the root folder.
    pub rows: Vec<Row>,
    /// The parts whose row is the file of their code: the page takes the
    /// path of the code from the row.
    pub in_files: Vec<StableName>,
    /// The files that are in no commit and that no part names, and with a
    /// final `/` the folders with only such files: a page that leaves the
    /// computer names them nowhere (D757).
    pub not_committed: BTreeSet<String>,
}

/// One item of a folder of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    /// A part of the row before it, by its position in the parts of now,
    /// then in the removed parts. The first is the part of the row itself,
    /// or -1 for none; each other one is a row under it.
    Part(i64),
    /// A file: `<name>`, or `<reason><sign>/<name>`.
    File(String),
    /// A folder: its text as for a file, with a final `/`, then its items.
    Folder(Vec<Row>),
}
