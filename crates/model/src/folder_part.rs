//! The folders that the running app needs and that are not code (28a): a content folder that the code reads and a static folder that a website serves, with the read of a path that gives them.

use crate::kind::PartKind;
use crate::map::Place;
use crate::stable_name::StableName;
use crate::values::Role;

/// A folder of files that the code reads while the app runs (28a, D502):
/// a data part on level 1. Only the core gives it, from the `ReadFact`s of
/// all readers (D541).
pub const CONTENT_FOLDER: PartKind = PartKind::new("content-folder", Role::Data, "content folder");

/// A folder that a website serves as it is (28a, D501): a part inside its
/// App. The reader of the App gives it.
pub const STATIC_FOLDER: PartKind = PartKind::new("static-folder", Role::Inside, "static folder");

/// The entry of a read whose path is not a fixed text (28a, D509).
pub const FOLDER_NOT_FIXED: &str =
    "content folders that the code names by a path that is not a fixed text";

/// One path that kept code reads (28a, "How a reader finds a content
/// folder"), from the root of the repository, in the tree or not. The
/// reader leaves out a path that leaves the repository and a path in a
/// folder that the map leaves out.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReadFact {
    /// The part that holds the call: a file.
    pub from: StableName,
    /// The fixed path, or the fixed start of the path; `.` for the root.
    pub path: String,
    /// True when the code adds names to the fixed start: then the folder
    /// can be below it.
    pub open: bool,
    pub place: Place,
}

/// One fact `served-folder` (19d): a "uses" with two paths in place of
/// stable names, because the reader does not know the parts of the other
/// readers. The core finds the parts (07e).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ServedFact {
    /// The `main` of the Worker: a file of the repository, in the tree or
    /// not (a file that a build writes). For Go and Rust code, the file
    /// with the call.
    pub from_path: String,
    /// The served folder.
    pub to_path: String,
    /// The key of the folder in the Wrangler file, or the call.
    pub place: Place,
    /// The folder as the file writes it.
    pub name: String,
    /// The path where the website serves the folder, when the code says it
    /// by a fixed text (28a).
    pub served_at: Option<String>,
}
