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
    /// The full hash of `HEAD` when the text was written (29a, D592).
    #[serde(deserialize_with = "required")]
    pub commit: Option<String>,
    /// True when the hash of the code of the entry is not the hash of the
    /// code of this map.
    pub code_changed: bool,
}

/// The writer of a text in a map that leaves the computer (29a, D596).
pub const A_PERSON: &str = "a person";

/// The writer as the words for a reader (29a, "Old text"): a person has the
/// name with no `human:`, which is only the form of the file.
#[must_use]
pub fn writer_words(by: &str) -> &str {
    match by.strip_prefix("human:").unwrap_or(by) {
        "" | "human" => A_PERSON,
        words => words,
    }
}

impl EntryText {
    /// Takes the name of a person out of the text: only a tool and its
    /// model (`<tool>/<model>`) and `unknown` stay (D596).
    pub fn hide_person(&mut self) {
        if let Some(by) = &mut self.by {
            let tool = !by.starts_with("human") && by.contains('/');
            if !tool && by != "unknown" {
                A_PERSON.clone_into(by);
            }
        }
    }

    /// The quiet line under the text (29a, "Old text"; D517, D592):
    /// `Written by <by> on <date>, for commit <short>.`, and that the code
    /// changed after the text. `None` when the entry says nothing of it.
    #[must_use]
    pub fn written(&self) -> Option<String> {
        let mut words = Vec::new();
        if let Some(by) = &self.by {
            words.push(format!(" by {}", writer_words(by)));
        }
        if let Some(at) = &self.at {
            words.push(format!(" on {}", at.get(..10).unwrap_or(at)));
        }
        if let Some(commit) = &self.commit {
            let comma = if words.is_empty() { "" } else { "," };
            words.push(format!(
                "{comma} for commit {}",
                commit.get(..7).unwrap_or(commit)
            ));
        }
        let mut line = Vec::new();
        if !words.is_empty() {
            line.push(format!("Written{}.", words.concat()));
        }
        if self.code_changed {
            line.push("The code changed after this text.".to_owned());
        }
        (!line.is_empty()).then(|| line.join(" "))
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

#[cfg(test)]
mod tests {
    use super::EntryText;

    #[test]
    fn only_the_name_of_a_person_goes() {
        for (by, shown) in [
            ("human:Ada L", "a person"),
            ("human:ada/l", "a person"),
            ("human", "a person"),
            ("Ada", "a person"),
            ("claude-code/claude-opus-5-5", "claude-code/claude-opus-5-5"),
            ("unknown", "unknown"),
        ] {
            let mut entry = EntryText {
                text: "A.".to_owned(),
                by: Some(by.to_owned()),
                at: None,
                commit: None,
                code_changed: false,
            };
            let words = match by {
                "human:Ada L" => "Ada L",
                "human:ada/l" => "ada/l",
                "human" => "a person",
                other => other,
            };
            assert_eq!(entry.written(), Some(format!("Written by {words}.")));
            entry.hide_person();
            assert_eq!(entry.by.as_deref(), Some(shown), "{by}");
        }
    }
}
