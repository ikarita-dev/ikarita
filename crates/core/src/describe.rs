//! The descriptions (07a, "The descriptions"; 02b, D52, D117): the
//! uniform text, and the description of a part from its `docComment` and
//! its `cargoDescription`.

use ikarita_model::{Description, PartFact, Text};

use crate::sentence::first_sentence;

/// The text made the same way for each reader: each CR LF and each CR
/// becomes LF, the spaces (and tabs) at the end of each line are removed,
/// and the empty lines at the start and at the end are removed. An empty
/// result is `None`. The place and the last line stay as they are.
pub(crate) fn uniform(text: &Text) -> Option<Text> {
    let unix = text.text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = unix
        .split('\n')
        .map(|line| line.trim_end_matches([' ', '\t']))
        .collect();
    let first = lines.iter().position(|line| !line.is_empty())?;
    let last = lines.iter().rposition(|line| !line.is_empty())?;
    Some(Text {
        text: lines[first..=last].join("\n"),
        place: text.place.clone(),
        last_line: text.last_line,
    })
}

/// The description of a part, or `None` when it has no text. A data store
/// always has none (D52).
pub(crate) fn description(part: &PartFact) -> Option<Description> {
    if part.kind.is_data_store() {
        return None;
    }
    let mut doc_comment = part.doc_comment.as_ref().and_then(uniform);
    let sentence = doc_comment
        .as_ref()
        .and_then(|text| first_sentence(&text.text));
    if sentence.is_none() {
        doc_comment = None;
    }
    let cargo_description = part.cargo_description.as_ref().and_then(uniform);
    let summary = match (&cargo_description, sentence) {
        (Some(cargo), _) => cargo.text.clone(),
        (None, Some(sentence)) => sentence,
        (None, None) => return None,
    };
    Some(Description {
        summary,
        doc_comment,
        cargo_description,
    })
}

#[cfg(test)]
mod tests;
