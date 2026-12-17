//! The file comment of a code file (19b, "Descriptions"; D226): the first
//! comment that is not for a tool or a licence, when an empty line, an
//! import or nothing comes after it, or when it has a tag of a file.

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use crate::parse::line_of;

/// The most nodes at the top of a file that the description looks at.
const TOP_ITEMS: usize = 64;

/// One node at the top of a file, in its order, as the description needs
/// it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Item<'a> {
    /// A comment with its text (markers included), its lines and the
    /// byte after it.
    Comment {
        text: &'a str,
        first_line: u32,
        last_line: u32,
        end: usize,
    },
    /// The `#!` line, or a directive such as `"use client"`.
    Skipped,
    /// An `import` statement, with its first line.
    Import { line: u32 },
    /// Each other statement, with its first line.
    Other { line: u32 },
}

/// The file comment: its text, and its first and last line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FileDoc {
    pub text: String,
    pub first_line: u32,
    pub last_line: u32,
}

/// The tags that make a comment the comment of the file.
const FILE_TAGS: [&str; 4] = ["@fileoverview", "@file", "@module", "@packageDocumentation"];

/// True for a comment of a tool or of a licence (19b, step 1).
fn is_for_a_tool(text: &str) -> bool {
    if text.starts_with("/*!") || text.starts_with("///") {
        return true;
    }
    let lower = text.to_ascii_lowercase();
    [
        "eslint-",
        "@ts-",
        "prettier-ignore",
        "biome-ignore",
        "spdx",
        "@license",
        "copyright",
    ]
    .iter()
    .any(|word| lower.contains(word))
}

/// The file comment of the items of a file; `error` is the first byte of
/// the first error of the tree, when it has one: the comment must end
/// before it.
pub(crate) fn file_doc(items: &[Item<'_>], error: Option<usize>) -> Option<FileDoc> {
    let mut at = 0;
    while let Some(item) = items.get(at) {
        match item {
            Item::Skipped => at += 1,
            Item::Comment { text, .. } if is_for_a_tool(text) => at += 1,
            _ => break,
        }
    }
    let Some(Item::Comment {
        text,
        first_line,
        last_line,
        end,
    }) = items.get(at)
    else {
        return None;
    };
    let mut group = vec![(*text, *first_line)];
    let (mut last, mut end) = (*last_line, *end);
    at += 1;
    if text.starts_with("//") {
        while let Some(Item::Comment {
            text,
            first_line,
            last_line,
            end: after,
        }) = items.get(at)
        {
            if !text.starts_with("//") || *first_line != last + 1 {
                break;
            }
            group.push((*text, *first_line));
            (last, end) = (*last_line, *after);
            at += 1;
        }
    }
    if error.is_some_and(|error| end > error) {
        return None;
    }
    let lines = lines_of(&group);
    let tagged = lines
        .iter()
        .any(|(_, line)| FILE_TAGS.iter().any(|tag| line.starts_with(tag)));
    let after_ok = match items.get(at) {
        None | Some(Item::Import { .. }) => true,
        Some(Item::Comment { first_line, .. } | Item::Other { line: first_line }) => {
            *first_line > last + 1
        }
        Some(Item::Skipped) => true,
    };
    if !after_ok && !tagged {
        return None;
    }
    text_of(lines)
}

/// The lines of the comments of a group with no markers, each with its
/// line in the file.
fn lines_of(group: &[(&str, u32)]) -> Vec<(u32, String)> {
    let mut lines = Vec::new();
    for (text, first) in group {
        if let Some(rest) = text.strip_prefix("//") {
            lines.push((*first, rest.strip_prefix(' ').unwrap_or(rest).to_owned()));
            continue;
        }
        let inner = text.strip_prefix("/**").or_else(|| text.strip_prefix("/*"));
        let inner = inner.unwrap_or(text);
        let inner = inner.strip_suffix("*/").unwrap_or(inner);
        for (offset, line) in inner.split('\n').enumerate() {
            let line = line.strip_suffix('\r').unwrap_or(line).trim_start();
            let line = line
                .strip_prefix("* ")
                .or_else(|| line.strip_prefix('*'))
                .unwrap_or(line);
            let number = u32::try_from(offset).map_or(u32::MAX, |n| first.saturating_add(n));
            lines.push((number, line.to_owned()));
        }
    }
    lines
}

/// Step 4: each tag line of a file keeps the text after the tag; the text
/// stops at the first other line that starts with `@`.
fn text_of(lines: Vec<(u32, String)>) -> Option<FileDoc> {
    let mut kept: Vec<(u32, String)> = Vec::new();
    for (number, line) in lines {
        let trimmed = line.trim();
        if let Some(tag) = FILE_TAGS.iter().find(|tag| {
            trimmed
                .strip_prefix(**tag)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace))
        }) {
            let rest = trimmed[tag.len()..].trim();
            if !rest.is_empty() {
                kept.push((number, rest.to_owned()));
            }
            continue;
        }
        if trimmed.starts_with('@') {
            break;
        }
        kept.push((number, line.trim_end().to_owned()));
    }
    let first = kept.iter().position(|(_, line)| !line.is_empty())?;
    let last = kept.iter().rposition(|(_, line)| !line.is_empty())?;
    let kept = &kept[first..=last];
    Some(FileDoc {
        text: kept
            .iter()
            .map(|(_, line)| line.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        first_line: kept[0].0,
        last_line: kept[kept.len() - 1].0,
    })
}

/// The nodes at the top of the file, for the description.
pub(crate) fn items<'a>(top: &[Node<'_>], source: &'a str) -> Vec<Item<'a>> {
    let mut items = Vec::new();
    let mut code = false;
    for node in top.iter().take(TOP_ITEMS) {
        let item = match node.kind() {
            "comment" => Item::Comment {
                text: crate::parse::text(*node, source),
                first_line: line_of(*node),
                last_line: u32::try_from(node.end_position().row)
                    .map_or(u32::MAX, |row| row.saturating_add(1)),
                end: node.end_byte(),
            },
            "hash_bang_line" => Item::Skipped,
            "expression_statement"
                if !code && node.named_child(0).is_some_and(|c| c.kind() == "string") =>
            {
                Item::Skipped
            }
            "import_statement" => Item::Import {
                line: line_of(*node),
            },
            _ => Item::Other {
                line: line_of(*node),
            },
        };
        code |= matches!(item, Item::Import { .. } | Item::Other { .. });
        items.push(item);
    }
    items
}

#[cfg(test)]
mod tests;
