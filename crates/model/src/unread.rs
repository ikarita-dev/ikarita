//! A file that says which parts there are, and that a reader could not read
//! (29a, D985, D986).

use serde::{Deserialize, Serialize};

/// One such file: parts can be missing on the map because of it. The tool
/// names it to the person; it is never in the map data.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unread {
    pub path: String,
    /// The line of the fault, when it is known.
    pub line: Option<u32>,
    /// What is wrong, as a part of a sentence; none when only the file is
    /// known.
    pub reason: Option<String>,
    /// True for a template of new projects, which nobody has to repair.
    pub template: bool,
}

impl Unread {
    /// A file with no line and no reason.
    #[must_use]
    pub fn file(path: &str) -> Self {
        Unread {
            path: path.to_owned(),
            line: None,
            reason: None,
            template: false,
        }
    }

    /// A file with its reason.
    #[must_use]
    pub fn because(path: &str, line: Option<u32>, reason: &str) -> Self {
        Unread {
            path: path.to_owned(),
            line,
            reason: Some(reason.to_owned()),
            template: false,
        }
    }
}
