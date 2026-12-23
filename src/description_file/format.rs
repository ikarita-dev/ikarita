//! The written form of a description file (29a, "The written form and the round trip"; D514): TOML that the tool reads, and writes in one form only, so that a write of a read gives the same bytes.

use std::collections::BTreeMap;

use ikarita_core::{Entry, entry_text};
use ikarita_model::NAME;
use toml_edit::{Document, Item, TableLike};

use crate::errors::ErrorMessage;
use crate::messages::{Notice, descriptions_bad, descriptions_key_unknown};

/// The start of the first line of each description file: with it, a file
/// is a file of the tool (29a, "The map folder and its files").
pub const HEADER: &str = "# The descriptions of the parts of ";

/// The keys of an entry that this version knows, in their written order.
const KEYS: [&str; 5] = ["text", "by", "at", "commit", "code"];

/// One description file: its entries by stable name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DescriptionFile {
    /// What the first line names: the label of the App, for example.
    pub title: String,
    pub entries: BTreeMap<String, FileEntry>,
}

/// One entry, with the keys that this version does not know and their
/// values as TOML.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileEntry {
    pub entry: Entry,
    pub unknown: BTreeMap<String, String>,
}

/// The line, from 1, of a byte of the text.
fn line_of(text: &str, at: Option<std::ops::Range<usize>>) -> Option<usize> {
    let start = at?.start.min(text.len());
    Some(
        text.as_bytes()[..start]
            .iter()
            .filter(|b| **b == b'\n')
            .count()
            + 1,
    )
}

/// The end of the first line of a file.
fn header_end() -> String {
    format!(". Write them with: {NAME} describe")
}

impl DescriptionFile {
    /// Reads the bytes of a file. `path` is for the messages.
    ///
    /// # Errors
    ///
    /// `descriptions-bad` with the line: a file that is not TOML, or an
    /// entry that breaks a rule of 29a.
    pub fn parse(path: &str, bytes: &[u8]) -> Result<(Self, Vec<Notice>), ErrorMessage> {
        let text = std::str::from_utf8(bytes)
            .map_err(|_| descriptions_bad(path, None, "the file is not UTF-8 text"))?;
        if let Some(at) = text
            .lines()
            .position(|line| line.starts_with("<<<<<<< ") || line.starts_with(">>>>>>> "))
        {
            return Err(descriptions_bad(
                path,
                Some(at + 1),
                "the file has a merge conflict",
            ));
        }
        let document = Document::parse(text).map_err(|error| {
            descriptions_bad(path, line_of(text, error.span()), "the file is not TOML")
        })?;
        let title = text
            .lines()
            .next()
            .and_then(|line| line.strip_prefix(HEADER))
            .map(|line| line.strip_suffix(header_end().as_str()).unwrap_or(line))
            .unwrap_or("this repository")
            .to_owned();
        let mut file = DescriptionFile {
            title,
            entries: BTreeMap::new(),
        };
        let mut notes = Vec::new();
        for (name, item) in document.iter() {
            let bad = |span, reason: &str| descriptions_bad(path, line_of(text, span), reason);
            let line = line_of(text, item.span().or_else(|| key_span(&document, name)));
            let Some(table) = item.as_table_like() else {
                return Err(bad(item.span(), &format!("{name} must be a table")));
            };
            let (entry, unknown) =
                read_entry(name, table).map_err(|(span, reason)| match span {
                    Some(span) => bad(Some(span), &reason),
                    None => descriptions_bad(path, line, &reason),
                })?;
            for key in unknown.keys() {
                let at = table.get(key).and_then(Item::span);
                notes.push(descriptions_key_unknown(path, line_of(text, at), key));
            }
            file.entries
                .insert(name.to_owned(), FileEntry { entry, unknown });
        }
        Ok((file, notes))
    }

    /// The bytes of the file in the one written form.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = format!("{HEADER}{}{}\n", self.title, header_end());
        for (name, FileEntry { entry, unknown }) in &self.entries {
            out.push_str(&format!("\n[{}]\n", quoted(name)));
            out.push_str(&format!("text = {}\n", text_value(&entry.text)));
            if let Some(by) = &entry.by {
                out.push_str(&format!("by = {}\n", quoted(by)));
            }
            if let Some(at) = &entry.at {
                out.push_str(&format!("at = {at}\n"));
            }
            if let Some(commit) = &entry.commit {
                out.push_str(&format!("commit = {}\n", quoted(commit)));
            }
            if let Some(code) = &entry.code {
                out.push_str(&format!("code = {}\n", quoted(code)));
            }
            for (key, value) in unknown {
                out.push_str(&format!("{} = {value}\n", key_text(key)));
            }
        }
        out
    }
}

/// The place of the key of a table in the text.
fn key_span(document: &Document<&str>, name: &str) -> Option<std::ops::Range<usize>> {
    document.as_table().key(name).and_then(toml_edit::Key::span)
}

type Broken = (Option<std::ops::Range<usize>>, String);

/// The entry of a table, and its unknown keys.
fn read_entry(
    name: &str,
    table: &dyn TableLike,
) -> Result<(Entry, BTreeMap<String, String>), Broken> {
    let text_of = |key: &str| -> Result<Option<String>, Broken> {
        match table.get(key) {
            None => Ok(None),
            Some(item) => match item.as_str() {
                Some(value) => Ok(Some(value.to_owned())),
                None => Err((item.span(), format!("{key} must be a text"))),
            },
        }
    };
    let Some(text) = text_of("text")? else {
        return Err((None, format!("the entry {name} has no text")));
    };
    let span = table.get("text").and_then(Item::span);
    let text = entry_text(&text)
        .map_err(|rule| (span, format!("text: {}", rule.trim_end_matches('.'))))?;
    let by = text_of("by")?;
    if let Some(rule) = by.as_deref().and_then(by_rule) {
        return Err((table.get("by").and_then(Item::span), format!("by {rule}")));
    }
    let at = match table.get("at") {
        None => None,
        Some(item) => match item
            .as_datetime()
            .filter(|at| at.date.is_some() && at.time.is_some() && at.offset.is_some())
        {
            Some(at) => Some(at.to_string()),
            None => {
                return Err((
                    item.span(),
                    "at must be a date and a time with an offset, for example 2026-12-23T09:00:00+09:00"
                        .to_owned(),
                ));
            }
        },
    };
    let commit = text_of("commit")?;
    if commit.as_deref().is_some_and(|commit| !is_commit(commit)) {
        let span = table.get("commit").and_then(Item::span);
        return Err((span, "commit must be the full hash of a commit".to_owned()));
    }
    let code = text_of("code")?;
    let mut unknown = BTreeMap::new();
    for (key, item) in table.iter().filter(|(key, _)| !KEYS.contains(key)) {
        let Ok(mut value) = item.clone().into_value() else {
            continue;
        };
        value.decor_mut().clear();
        unknown.insert(key.to_owned(), value.to_string());
    }
    Ok((
        Entry {
            text,
            by,
            at,
            commit,
            code,
        },
        unknown,
    ))
}

/// True for the full hash of a commit: 40 or 64 lowercase hexadecimal
/// digits.
fn is_commit(text: &str) -> bool {
    matches!(text.len(), 40 | 64)
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The rule that an actor breaks (29a, `by`), or `None`: one line with a
/// text, no control character, at most 200 bytes.
#[must_use]
pub fn by_rule(by: &str) -> Option<&'static str> {
    if by.trim().is_empty() || by.trim() != by {
        return Some("must name who wrote the text, with no space at its ends");
    }
    if by.chars().any(char::is_control) {
        return Some("must be one line with no control characters");
    }
    (by.len() > 200).then_some("must have at most 200 bytes")
}

/// The value of a text: a basic string on one line, else a multi-line
/// basic string that starts on a new line.
fn text_value(text: &str) -> String {
    if !text.contains('\n') {
        return quoted(text);
    }
    let mut body = text.replace('\\', "\\\\").replace("\"\"\"", "\"\"\\\"");
    if body.ends_with('"') {
        body.pop();
        body.push_str("\\\"");
    }
    format!("\"\"\"\n{body}\"\"\"")
}

/// A basic string of TOML on one line.
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\t' => out.push('\t'),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A key: bare when it can be, else quoted.
fn key_text(key: &str) -> String {
    let bare = !key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'));
    if bare { key.to_owned() } else { quoted(key) }
}
