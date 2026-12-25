//! What one Go file says of its folders: the JSON of the parse child.

use ikarita_model::FolderUse;

use super::{Embed, Flow, Sink};

/// One path of a running program: it starts where the program starts.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct GoPath {
    pub path: String,
    pub open: bool,
    pub used: FolderUse,
    pub line: u32,
}

/// A served folder whose path has a name of another file or a value of the
/// running program: its line, and the path where the code serves it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct OpenServe {
    pub line: u32,
    pub at: Option<String>,
}

/// The folders of one file.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct GoFolders {
    pub paths: Vec<GoPath>,
    /// The first line of a read whose path is not a fixed text.
    pub read_dynamic: Option<u32>,
    /// The served folders whose path this file alone does not say.
    pub serve_open: Vec<OpenServe>,
    pub embeds: Vec<Embed>,
    pub flows: Vec<Flow>,
    pub sinks: Vec<Sink>,
}
