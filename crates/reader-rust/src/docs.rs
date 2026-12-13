//! One text from a set of doc attributes (04b, "Descriptions"): the
//! lines of the values, the stars of a block comment, the common indent,
//! and the blank lines at the start and the end.

use crate::attrs::DocValue;
use ikarita_model::{Place, Text};

/// The description of a module (04b): the inner doc attributes of `inner`
/// (the top of its file, or inside its braces); when it has none, the
/// outer doc attributes of `outer` (on its `mod` item). Each set comes
/// with the path of its file.
pub(crate) fn module_description(
    inner: (&str, &[DocValue]),
    outer: (&str, &[DocValue]),
) -> Option<Text> {
    if inner.1.is_empty() {
        text(outer.0, outer.1)
    } else {
        text(inner.0, inner.1)
    }
}

/// The text of the inner doc attributes, for the root doc comment of a
/// crate (04b).
pub(crate) fn inner_description(path: &str, inner: &[DocValue]) -> Option<Text> {
    text(path, inner)
}

/// One text from the values, in source order, with the line of the first
/// value and the last line of the last value; `None` when the text is
/// empty.
pub(crate) fn text(path: &str, values: &[DocValue]) -> Option<Text> {
    let (first, last) = (values.first()?, values.last()?);
    let mut lines: Vec<String> = Vec::new();
    for value in values {
        let value_lines: Vec<&str> = value.text.split('\n').collect();
        if value.block && starred(&value_lines) {
            lines.extend(value_lines.iter().map(|line| unstar(line)));
        } else {
            lines.extend(value_lines.iter().map(|line| (*line).to_owned()));
        }
    }
    let indent = lines
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().take_while(|c| *c == ' ' || *c == '\t').count())
        .min()
        .unwrap_or(0);
    let mut lines: Vec<String> = lines
        .iter()
        .map(|line| {
            let kept: String = line.chars().skip(indent).collect();
            kept.trim_end().to_owned()
        })
        .collect();
    while lines.first().is_some_and(String::is_empty) {
        lines.remove(0);
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    let joined = lines.join("\n");
    if joined.is_empty() {
        return None;
    }
    Some(Text {
        text: joined,
        place: Place::line(path, first.first_line),
        last_line: last.last_line,
    })
}

/// True when each non-blank line starts with spaces or tabs and then `*`.
fn starred(lines: &[&str]) -> bool {
    lines
        .iter()
        .filter(|line| !line.trim().is_empty())
        .all(|line| line.trim_start_matches([' ', '\t']).starts_with('*'))
}

/// The line without its leading spaces and tabs, one `*` and one space.
fn unstar(line: &str) -> String {
    let rest = line.trim_start_matches([' ', '\t']);
    let rest = rest.strip_prefix('*').unwrap_or(rest);
    rest.strip_prefix(' ').unwrap_or(rest).to_owned()
}

#[cfg(test)]
mod tests;
