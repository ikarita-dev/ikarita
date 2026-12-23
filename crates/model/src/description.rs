//! The description of a part (02b, 29a): its summary, the text of its entry in a description file, and the texts of the code.

use serde::{Deserialize, Serialize};

use crate::map::{Place, required};

/// The description of a part (02b, D52, D117, D516): the text of its
/// entry in the description file, then the texts of the code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Description {
    pub summary: String,
    #[serde(deserialize_with = "required")]
    pub description_file: Option<EntryText>,
    #[serde(deserialize_with = "required")]
    pub doc_comment: Option<Text>,
    #[serde(deserialize_with = "required")]
    pub manifest_description: Option<Text>,
}

/// The text of a part in its description file (29a): who wrote it, when
/// (RFC 3339), and whether the code changed after it. An entry that a
/// person wrote by hand can have no `by` and no `at`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EntryText {
    pub text: String,
    #[serde(deserialize_with = "required")]
    pub by: Option<String>,
    #[serde(deserialize_with = "required")]
    pub at: Option<String>,
    /// True when the hash of the code of the entry is not the hash of the
    /// code of this map.
    pub code_changed: bool,
}

impl EntryText {
    /// The quiet line under the text (29a, "Old text"; D517): `Written by
    /// <by> on <date>.`, and that the code changed after the text. `None`
    /// when the entry says nothing of it.
    #[must_use]
    pub fn written(&self) -> Option<String> {
        let date = self.at.as_deref().map(|at| at.get(..10).unwrap_or(at));
        let mut line = match (&self.by, date) {
            (Some(by), Some(date)) => format!("Written by {by} on {date}."),
            (Some(by), None) => format!("Written by {by}."),
            (None, Some(date)) => format!("Written on {date}."),
            (None, None) => String::new(),
        };
        if self.code_changed {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str("The code changed after this text.");
        }
        (!line.is_empty()).then_some(line)
    }
}

/// One text of a description, with its first line and its last line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Text {
    pub text: String,
    pub place: Place,
    pub last_line: u32,
}
