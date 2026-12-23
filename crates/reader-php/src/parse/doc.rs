use serde::{Deserialize, Serialize};

/// The text of a PHPDoc block with no markers and no tags, and its lines
/// (from 1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Doc {
    pub text: String,
    pub first_line: u32,
    pub last_line: u32,
}

/// The words that editors and `bin/cake bake` put beside the name of a
/// class (31b, D563).
const KINDS: [&str; 12] = [
    "class",
    "interface",
    "trait",
    "enum",
    "controller",
    "model",
    "table",
    "entity",
    "component",
    "helper",
    "behavior",
    "command",
];

/// The signs of a licence text.
const LICENCE: [&str; 5] = [
    "copyright",
    "spdx",
    "@license",
    "(c)",
    "this file is part of",
];

/// True for the text of a comment that PHP gives as a doc comment.
pub(super) fn is_block(comment: &str) -> bool {
    comment.len() > 4
        && comment.starts_with("/**")
        && comment.ends_with("*/")
        && comment[3..].starts_with([' ', '\t', '\r', '\n'])
}

/// The description of the PHPDoc block above the class `name` (31b, D562,
/// D563), at the row `row` (from 0).
pub(super) fn of_class(block: &str, row: usize, name: &str) -> Option<Doc> {
    let doc = without_name(read(block, row)?, name)?;
    (!has_licence(&doc.text)).then_some(doc)
}

/// The text with no line at its start that only says the name (D601):
/// `Class Entity`, then `The base class of a book.`.
fn without_name(mut doc: Doc, name: &str) -> Option<Doc> {
    loop {
        let (first, rest) = doc.text.split_once('\n').unwrap_or((&doc.text, ""));
        if !first.trim().is_empty() && !repeats(first, name) && !names_a_class(first) {
            return Some(doc);
        }
        if rest.is_empty() {
            return None;
        }
        doc.text = rest.to_owned();
        doc.first_line += 1;
    }
}

/// True for `Class Order.`: one word after the kind. It can be an old name
/// of the class, so the name does not count.
fn names_a_class(line: &str) -> bool {
    let mut words = line.trim().trim_end_matches('.').split_whitespace();
    let kind = words
        .next()
        .is_some_and(|word| matches!(word, "Class" | "Interface" | "Trait" | "Enum"));
    let one = words
        .next()
        .is_some_and(|word| word.starts_with(|c: char| c.is_ascii_uppercase() || c == '\\'));
    kind && one && words.next().is_none()
}

/// The description of the first PHPDoc block of a file with no class.
pub(super) fn of_file(block: &str, row: usize) -> Option<Doc> {
    if has_licence(block) {
        return None;
    }
    read(block, row)
}

fn has_licence(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    LICENCE.iter().any(|sign| lower.contains(sign))
}

fn read(block: &str, row: usize) -> Option<Doc> {
    let inner = block.strip_prefix("/**")?.strip_suffix("*/")?;
    let mut kept: Vec<(usize, String)> = Vec::new();
    for (at, line) in inner.split('\n').enumerate() {
        let line = line.trim_end();
        let line = if at == 0 {
            line.trim_start()
        } else {
            let line = line.trim_start();
            let line = line.strip_prefix('*').unwrap_or(line);
            line.strip_prefix(' ').unwrap_or(line)
        };
        if line.trim_start().starts_with('@') {
            break;
        }
        kept.push((row + at, inline_tags(line)));
    }
    while kept.last().is_some_and(|(_, line)| line.trim().is_empty()) {
        kept.pop();
    }
    let start = kept.iter().position(|(_, line)| !line.trim().is_empty())?;
    let kept = &kept[start..];
    if is_divider(&kept[0].1) {
        return None;
    }
    let text = kept
        .iter()
        .map(|(_, line)| line.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    if text.trim().is_empty() {
        return None;
    }
    let line = |row: usize| u32::try_from(row + 1).unwrap_or(u32::MAX);
    Some(Doc {
        text,
        first_line: line(kept[0].0),
        last_line: line(kept[kept.len() - 1].0),
    })
}

/// `{@see X}` and `{@link X}` give `X`; `{@inheritdoc}` gives nothing.
fn inline_tags(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(start) = rest.find("{@") {
        let Some(length) = rest[start..].find('}') else {
            break;
        };
        out.push_str(&rest[..start]);
        let tag = &rest[start + 2..start + length];
        if let Some((_, value)) = tag.split_once(char::is_whitespace) {
            out.push_str(value.trim());
        }
        rest = &rest[start + length + 1..];
    }
    out.push_str(rest);
    out.trim_end().to_owned()
}

/// True for a section divider (D396).
fn is_divider(text: &str) -> bool {
    text.trim_start()
        .chars()
        .take_while(|c| matches!(c, '─' | '━' | '-' | '=' | '*' | '#' | '~' | '_' | '|'))
        .count()
        >= 2
}

/// The letters and digits of a text, in lowercase.
fn key(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// True when the text only repeats the name of the class: `Class Order`,
/// `Orders Controller`, `Orders Model` above `OrdersTable`.
fn repeats(text: &str, name: &str) -> bool {
    let text = key(text);
    let short = key(name.rsplit('\\').next().unwrap_or(name));
    let stems = KINDS
        .iter()
        .filter_map(|kind| short.strip_suffix(kind))
        .filter(|stem| !stem.is_empty())
        .map(str::to_owned);
    let mut names: Vec<String> = vec![short.clone(), key(name)];
    names.extend(stems);
    names.iter().any(|name| {
        text == *name
            || KINDS.iter().any(|kind| {
                text.strip_prefix(kind) == Some(name) || text.strip_suffix(kind) == Some(name)
            })
    })
}

#[cfg(test)]
mod tests {
    use super::{is_block, of_class, of_file};

    fn class(block: &str, name: &str) -> Option<String> {
        of_class(block, 0, name).map(|doc| doc.text)
    }

    #[test]
    fn the_text_stops_at_the_first_tag() {
        let block =
            "/**\n * One purchase.\n * See {@see Customer}.\n *\n * @property int $total\n */";
        let doc = of_class(block, 4, "App\\Order").expect("a doc");
        assert_eq!(doc.text, "One purchase.\nSee Customer.");
        assert_eq!((doc.first_line, doc.last_line), (6, 7));
        assert_eq!(class("/** One line. */", "A").as_deref(), Some("One line."));
    }

    #[test]
    fn these_texts_are_no_description() {
        for block in [
            "/**\n * @package App\n */",
            "/** {@inheritdoc} */",
            "/**\n * Copyright (c) Someone\n */",
            "/**\n * ==== Orders ====\n */",
            "/**\n *\n */",
        ] {
            assert_eq!(class(block, "Order"), None, "{block}");
        }
    }

    #[test]
    fn a_text_that_only_repeats_the_name_is_no_description() {
        for (text, name) in [
            ("Class Order", "App\\Order"),
            ("Class App\\Order", "App\\Order"),
            ("Order.", "Order"),
            ("Order class", "Order"),
            ("Orders Controller", "OrdersController"),
            ("Orders Model", "OrdersTable"),
            ("Class OrdersTable", "OrdersTable"),
            ("Order Entity", "Order"),
        ] {
            assert_eq!(class(&format!("/** {text} */"), name), None, "{text}");
        }
        for (text, name) in [
            ("Orders of a customer", "Orders"),
            ("The order model", "Order"),
            ("Model of a car", "Car"),
        ] {
            assert!(class(&format!("/** {text} */"), name).is_some(), "{text}");
        }
    }

    #[test]
    fn a_first_line_that_only_says_a_name_goes() {
        let block = "/**\n * Class OldName\n *\n * The base of a book.\n */";
        let doc = of_class(block, 0, "App\\Entity").expect("a doc");
        assert_eq!(doc.text, "The base of a book.");
        assert_eq!((doc.first_line, doc.last_line), (4, 4));
        assert_eq!(class("/** Class OldName. */", "Entity"), None);
        assert!(class("/** Class of a ship. */", "Ship").is_some());
    }

    #[test]
    fn a_licence_block_never_describes_a_file() {
        let block = "/**\n * The shop.\n * @license MIT\n */";
        assert_eq!(of_file(block, 0), None);
        assert!(of_file("/** Formats a price. */", 0).is_some());
    }

    #[test]
    fn php_needs_a_space_after_the_stars() {
        assert!(is_block("/** A. */"));
        assert!(!is_block("/* A. */"));
        assert!(!is_block("/***/"));
        assert!(!is_block("/**A. */"));
    }
}
