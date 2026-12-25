//! The folders that the running app needs and that are not code (28a): a content folder that the code reads and a static folder that a website serves, with the read of a path that gives them.

use crate::kind::PartKind;
use crate::map::Place;
use crate::stable_name::StableName;
use crate::values::{FactKind, Role};

/// A folder of files that the code reads while the app runs (28a, D502):
/// a data part on level 1. Only the core gives it, from the `ReadFact`s of
/// all readers (D541).
pub const CONTENT_FOLDER: PartKind = PartKind::new("content-folder", Role::Data, "content folder");

/// A folder that a website serves as it is (28a, D501): a part inside its
/// App. The reader of the App gives it.
pub const STATIC_FOLDER: PartKind = PartKind::new("static-folder", Role::Inside, "static folder");

/// The file or the folder that gives the routes of an App (33b): the way
/// in. It has the fact `urls`.
pub const ROUTE_FILE: PartKind = PartKind::new("route-file", Role::Inside, "routes");

/// A folder of templates (33b): the core gives it the facts of its files.
pub const TEMPLATE_FOLDER: PartKind = PartKind::new("template-folder", Role::Inside, "templates");

/// The folder of the settings of an App (33b). Its values never leave the
/// reader.
pub const CONFIG_FOLDER: PartKind = PartKind::new("config-folder", Role::Inside, "settings");

/// The entry of an App whose way in no reader finds (33a, "What the map did
/// not look for").
pub const NO_WAY_IN: &str = "the way in of this app: no pattern of this tool knows its routes";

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

/// One file for the browser that code names, and that can be a part of
/// another reader (33b, need 3): the page of Vue that a controller of
/// Laravel shows, or the script that a view of Rails loads (33f). The core
/// finds its folder.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ShownFact {
    /// The part that holds the call.
    pub from: StableName,
    /// `ShowsPage` for a page, `LoadsScript` for a script.
    pub fact: FactKind,
    /// The file, and the folder that holds all such files.
    pub path: String,
    pub root: String,
    /// The name of the file, as the card shows it.
    pub name: String,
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
