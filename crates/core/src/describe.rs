//! The descriptions (07a, "The descriptions"; 02b, D52, D117): the
//! uniform text, and the description of a part from its `docComment` and
//! its `manifestDescription`.

use ikarita_model::{Description, PartFact, Text};

use crate::sentence::first_sentence;

/// The text made the same way for each reader: each CR LF and each CR
/// becomes LF, the spaces (and tabs) at the end of each line are removed,
/// and the empty lines at the start and at the end are removed. An empty
/// result is `None`. The place and the last line stay as they are.
pub(crate) fn uniform(text: &Text) -> Option<Text> {
    Some(Text {
        text: uniform_text(&text.text)?,
        place: text.place.clone(),
        last_line: text.last_line,
    })
}

/// The uniform form of a text alone.
pub(crate) fn uniform_text(text: &str) -> Option<String> {
    let unix = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = unix
        .split('\n')
        .map(|line| line.trim_end_matches([' ', '\t']))
        .collect();
    let first = lines.iter().position(|line| !line.is_empty())?;
    let last = lines.iter().rposition(|line| !line.is_empty())?;
    Some(lines[first..=last].join("\n"))
}

/// The description of a part, or `None` when it has no text. Only a
/// code part has one in the code (D52).
pub(crate) fn description(part: &PartFact) -> Option<Description> {
    if !part.role.is_code() {
        return None;
    }
    code_description(
        part.doc_comment.as_ref().and_then(uniform),
        part.manifest_description.as_ref().and_then(uniform),
    )
}

/// The description from the two uniform texts of the code (D117).
pub(crate) fn code_description(
    doc_comment: Option<Text>,
    manifest_description: Option<Text>,
) -> Option<Description> {
    let mut doc_comment = doc_comment;
    let sentence = doc_comment
        .as_ref()
        .and_then(|text| first_sentence(&text.text));
    if sentence.is_none() {
        doc_comment = None;
    }
    let summary = match (&manifest_description, sentence) {
        (Some(manifest), _) => manifest.text.clone(),
        (None, Some(sentence)) => sentence,
        (None, None) => return None,
    };
    Some(Description {
        summary,
        description_file: None,
        doc_comment,
        manifest_description,
    })
}

#[cfg(test)]
mod tests;
