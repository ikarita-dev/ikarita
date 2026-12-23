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
