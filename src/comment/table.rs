//! The table of the changed parts, the most used first (37a).

use ikarita_core::{PartState, TouchedPart};

use super::escape::At::Table;
use super::escape::{code, words};
use super::lists::{ROWS, closed, split};
use super::{Facts, Form};

/// The most characters of a description.
const LONGEST: usize = 140;

/// The changed parts, the most used first.
pub(super) fn table(facts: &Facts, form: Form) -> Vec<String> {
    let parts = &facts.touched.parts;
    if parts.is_empty() {
        return Vec::new();
    }
    let counts = parts.iter().any(|part| part.lists || !part.urls.is_empty());
    let head = || {
        let (names, line) = if counts {
            ("| Changed part | URLs that use it |", "| --- | ---: |")
        } else {
            ("| Changed part |", "| --- |")
        };
        vec![names.to_owned(), line.to_owned()]
    };
    let rows = |parts: &[TouchedPart]| {
        let mut lines = head();
        lines.extend(parts.iter().map(|part| row(part, counts)));
        lines
    };
    let (open, rest) = split(parts, ROWS);
    let mut lines = vec![String::new()];
    lines.extend(rows(open));
    let words = format!("{} more changed parts", rest.len());
    lines.extend(closed(&words, rest, form, rows));
    lines
}

fn row(part: &TouchedPart, counts: bool) -> String {
    let state = match part.state {
        PartState::New => " (new)",
        PartState::Changed => "",
        PartState::Removed => " (removed)",
    };
    let description = part.description.as_deref().and_then(sentence);
    let description = description.map(|own| format!("<br>{own}"));
    let name = code(&part.path, Table);
    let start = format!("| {name}{state}{} |", description.unwrap_or_default());
    if !counts {
        return start;
    }
    let number = match part.urls.len() {
        0 if part.lists => "lists URLs".to_owned(),
        0 => "–".to_owned(),
        number => number.to_string(),
    };
    format!("{start} {number} |")
}

/// The first sentence of a description; none for a text that is only a web
/// address.
fn sentence(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() || (text.contains("://") && !text.contains(char::is_whitespace)) {
        return None;
    }
    // `e.g. ` ends no sentence.
    let ends = text.char_indices().filter(|(at, sign)| {
        let mut after = text[at + sign.len_utf8()..].chars();
        matches!(sign, '.' | '!' | '?')
            && after.next().is_some_and(char::is_whitespace)
            && after
                .find(|sign| !sign.is_whitespace())
                .is_some_and(|sign| !sign.is_lowercase())
    });
    let end = ends.map(|(at, _)| at + 1).next().unwrap_or(text.len());
    Some(words(&text[..end], LONGEST, Table))
}
