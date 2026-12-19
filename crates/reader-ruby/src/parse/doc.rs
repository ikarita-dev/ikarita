//! The comments of a Ruby file that can be a description (27b, "The
//! description of a file"; D405): the `#` block directly above a `class`
//! or `module` line, and the first comment of the file. A line for a
//! tool (a magic comment, `#!`, RuboCop) never counts and ends a block;
//! a divider is never a description; a YARD tag ends the text.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The text of a description, without the `#` markers, and its lines
/// (from 1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Doc {
    pub text: String,
    pub first_line: u32,
    pub last_line: u32,
}

/// The comments of a file that fill a whole line, by their row (from 0),
/// with their text from the `#`.
pub(crate) type Comments<'a> = BTreeMap<usize, &'a str>;

/// The texts of a magic comment, after `#` and the spaces (27b, step 1).
const MAGIC: [&str; 7] = [
    "frozen_string_literal:",
    "encoding:",
    "coding:",
    "-*-",
    "typed:",
    "warn_indent:",
    "shareable_constant_value:",
];

/// The words that make a line a line for a tool, in any case (27b).
const TOOL_WORDS: [&str; 7] = [
    "rubocop:",
    "standard:",
    ":nodoc:",
    "@generated",
    "spdx",
    "@license",
    "copyright",
];

/// True for a line that is for a tool and never a description.
pub(crate) fn is_tool_line(comment: &str) -> bool {
    if comment.starts_with("#!") || comment.starts_with("=begin") {
        return true;
    }
    let body = comment.trim_start_matches('#').trim_start();
    let lower = body.to_ascii_lowercase();
    MAGIC.iter().any(|magic| lower.starts_with(magic))
        || TOOL_WORDS.iter().any(|word| lower.contains(word))
}

/// The doc comment of a statement on the row `row` (from 0): the run of
/// comment lines that ends on the row just before it.
pub(crate) fn above(comments: &Comments<'_>, row: usize) -> Option<Doc> {
    let mut lines: Vec<(usize, &str)> = Vec::new();
    let mut at = row;
    while at > 0 {
        at -= 1;
        match comments.get(&at) {
            Some(comment) if !is_tool_line(comment) => lines.push((at, comment)),
            _ => break,
        }
    }
    lines.reverse();
    finish(&lines)
}

/// The first comment of the file before any code, when an empty line or
/// nothing comes after it (27b, step 4). `lines` are the lines of the
/// file.
pub(crate) fn file_comment(comments: &Comments<'_>, lines: &[&str]) -> Option<Doc> {
    let mut at = 0;
    while let Some(line) = lines.get(at) {
        let is_comment = comments.contains_key(&at);
        if line.trim().is_empty() || (is_comment && is_tool_line(comments[&at])) {
            at += 1;
            continue;
        }
        if !is_comment {
            return None;
        }
        let mut run: Vec<(usize, &str)> = Vec::new();
        while let Some(comment) = comments.get(&at).filter(|c| !is_tool_line(c)) {
            run.push((at, comment));
            at += 1;
        }
        let after = lines.get(at).map_or("", |line| line.trim());
        return if after.is_empty() { finish(&run) } else { None };
    }
    None
}

/// The text of a run of comment lines: no description for a divider; the
/// `#` and one space removed; the text stops at a YARD tag (27b, steps 5
/// and 6).
fn finish(run: &[(usize, &str)]) -> Option<Doc> {
    let texts: Vec<(usize, &str)> = run
        .iter()
        .map(|(row, comment)| {
            let body = comment.strip_prefix('#').unwrap_or(comment);
            (*row, body.strip_prefix(' ').unwrap_or(body).trim_end())
        })
        .collect();
    let first = texts.iter().find(|(_, text)| !text.trim().is_empty())?;
    if is_divider(first.1) {
        return None;
    }
    let mut kept: Vec<(usize, &str)> = Vec::new();
    for (row, text) in texts {
        if text.trim_start().starts_with('@') {
            break;
        }
        kept.push((row, text));
    }
    while kept.last().is_some_and(|(_, text)| text.trim().is_empty()) {
        kept.pop();
    }
    let start = kept.iter().position(|(_, text)| !text.trim().is_empty())?;
    let kept = &kept[start..];
    let line = |row: usize| u32::try_from(row + 1).unwrap_or(u32::MAX);
    Some(Doc {
        text: kept
            .iter()
            .map(|(_, text)| *text)
            .collect::<Vec<_>>()
            .join("\n"),
        first_line: line(kept[0].0),
        last_line: line(kept[kept.len() - 1].0),
    })
}

/// True for a section divider (D396): the text starts with two or more of
/// `─ ━ - = * # ~ _`.
fn is_divider(text: &str) -> bool {
    text.trim_start()
        .chars()
        .take_while(|c| matches!(c, '─' | '━' | '-' | '=' | '*' | '#' | '~' | '_'))
        .count()
        >= 2
}

#[cfg(test)]
mod tests {
    use super::{Comments, above, file_comment, is_tool_line};

    fn comments<'a>(lines: &[&'a str]) -> Comments<'a> {
        lines
            .iter()
            .enumerate()
            .filter(|(_, line)| line.trim_start().starts_with('#'))
            .map(|(row, line)| (row, line.trim_start()))
            .collect()
    }

    fn doc_above(text: &str, row: usize) -> Option<String> {
        let lines: Vec<&str> = text.lines().collect();
        above(&comments(&lines), row).map(|doc| doc.text)
    }

    #[test]
    fn the_block_directly_above_the_line_is_the_doc() {
        let text =
            "# frozen_string_literal: true\n\n# One order.\n# Its lines.\nclass Order\nend\n";
        assert_eq!(
            doc_above(text, 4).as_deref(),
            Some("One order.\nIts lines.")
        );
        let lines: Vec<&str> = text.lines().collect();
        let doc = above(&comments(&lines), 4).expect("a doc");
        assert_eq!((doc.first_line, doc.last_line), (3, 4));
    }

    #[test]
    fn an_empty_line_a_tool_line_or_a_divider_gives_no_doc() {
        assert_eq!(doc_above("# One order.\n\nclass Order\n", 2), None);
        assert_eq!(
            doc_above("# One order.\n# rubocop:disable Metrics\nclass Order\n", 2),
            None
        );
        assert_eq!(doc_above("# ====\n# Orders\nclass Order\n", 2), None);
        assert_eq!(doc_above("# :nodoc:\nclass Order\n", 1), None);
    }

    #[test]
    fn a_yard_tag_ends_the_text() {
        let text = "# Refunds money.\n# @param id [Integer]\nclass Refund\n";
        assert_eq!(doc_above(text, 2).as_deref(), Some("Refunds money."));
    }

    #[test]
    fn the_first_comment_of_the_file_needs_an_empty_line_after_it() {
        let file = |text: &str| {
            let lines: Vec<&str> = text.lines().collect();
            file_comment(&comments(&lines), &lines).map(|doc| doc.text)
        };
        assert_eq!(
            file("#!/usr/bin/env ruby\n# frozen_string_literal: true\n\n# The API.\n\nrun App\n")
                .as_deref(),
            Some("The API.")
        );
        assert_eq!(file("# The API.\nrun App\n"), None);
        assert_eq!(file("# The API.\n").as_deref(), Some("The API."));
        assert_eq!(file("run App\n# Late.\n\n"), None);
    }

    #[test]
    fn the_tool_lines() {
        for line in [
            "#!/usr/bin/env ruby",
            "# frozen_string_literal: true",
            "# -*- coding: utf-8 -*-",
            "# typed: strict",
            "# Copyright 2026 Someone",
            "# SPDX-License-Identifier: MIT",
        ] {
            assert!(is_tool_line(line), "{line}");
        }
        assert!(!is_tool_line("# One order."));
    }
}
