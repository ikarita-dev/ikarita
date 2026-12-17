//! The place of the Cargo description of a crate (04b, "Descriptions"):
//! the line of the key `description` in `[package]`, or in
//! `[workspace.package]` of the root `Cargo.toml` when the crate takes it
//! from its workspace.

use std::ops::Range;

use ikarita_model::{Place, Text};
use toml_edit::{Document, Item, TableLike};

/// The lines of the key `description` and of the end of its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Lines {
    key: u32,
    last: u32,
}

/// Where the description of a package is written.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Found {
    Here(Lines),
    /// `description.workspace = true`, or `description = { workspace =
    /// true }`.
    Workspace,
}

/// The Cargo description as a text with its place. `read` gives the text
/// of a file of the tree. When the line of the key cannot be found, the
/// place is the `Cargo.toml` with no line.
pub(crate) fn manifest_description(
    description: &str,
    manifest: &str,
    workspace_manifest: &str,
    read: &dyn Fn(&str) -> Option<String>,
) -> Text {
    let found = read(manifest).and_then(|text| find(&text, &["package"]));
    let (path, lines) = match found {
        Some(Found::Here(lines)) => (manifest, Some(lines)),
        Some(Found::Workspace) => {
            let lines = read(workspace_manifest)
                .and_then(|root| find(&root, &["workspace", "package"]))
                .and_then(|found| match found {
                    Found::Here(lines) => Some(lines),
                    Found::Workspace => None,
                });
            match lines {
                Some(lines) => (workspace_manifest, Some(lines)),
                None => (manifest, None),
            }
        }
        None => (manifest, None),
    };
    // When the line cannot be found, the place is the whole file (04a).
    let (place, last_line) = match lines {
        Some(lines) => (Place::line(path, lines.key), lines.last),
        None => (Place::file(path), 1),
    };
    Text {
        text: description.to_owned(),
        place,
        last_line,
    }
}

/// True when the text of a `Cargo.toml` has a table `[workspace]`.
pub(crate) fn has_workspace_table(text: &str) -> bool {
    Document::parse(text).is_ok_and(|document| document.as_table().contains_key("workspace"))
}

/// The key `description` in the table at the path of table names.
fn find(text: &str, tables: &[&str]) -> Option<Found> {
    let document = Document::parse(text).ok()?;
    let mut table: &dyn TableLike = document.as_table();
    for name in tables {
        table = table.get(name)?.as_table_like()?;
    }
    let (key, item) = table.get_key_value("description")?;
    let inherited = match item {
        Item::Table(inner) => inner.get("workspace").and_then(Item::as_bool),
        Item::Value(value) => value
            .as_inline_table()
            .and_then(|inner| inner.get("workspace"))
            .and_then(toml_edit::Value::as_bool),
        _ => None,
    };
    if inherited == Some(true) {
        return Some(Found::Workspace);
    }
    let key = key.span()?;
    let value = item.span()?;
    Some(Found::Here(Lines {
        key: line_of(text, &key, false),
        last: line_of(text, &value, true),
    }))
}

/// The line of the start of the range, or of its last byte.
fn line_of(text: &str, range: &Range<usize>, end: bool) -> u32 {
    let at = if end {
        range.end.saturating_sub(1)
    } else {
        range.start
    };
    let before = text.get(..at).unwrap_or(text);
    u32::try_from(before.matches('\n').count() + 1).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests;
