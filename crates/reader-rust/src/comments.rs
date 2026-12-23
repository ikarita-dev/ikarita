//! The comments of a Rust file (29a, D595), from its tokens, and of a TOML file, from its tree.

use std::ops::Range;
use std::str::FromStr as _;

use ikarita_model::Comments;
use proc_macro2::{TokenStream, TokenTree};
use toml_edit::{Document, Item, Table, Value};

use crate::guard::TOKENS;
use crate::source::forget_spans;

/// The comments and the tokens on more than one line; `None` for a text
/// that is not Rust or TOML.
pub(crate) fn comments(path: &str, text: &str) -> Option<Comments> {
    if path.ends_with(".toml") {
        return of_toml(text);
    }
    // The first line `#!…` is no token.
    let start = if text.starts_with("#!") && !text[2..].trim_start().starts_with('[') {
        text.find('\n').unwrap_or(text.len())
    } else {
        0
    };
    let found = of_rust(&text[start..]).map(|mut found| {
        for range in found.comments.iter_mut().chain(&mut found.solid) {
            *range = range.start + start..range.end + start;
        }
        found
    });
    forget_spans();
    found
}

/// All between two tokens of a Rust text is a space or a comment, and a
/// doc comment is a token whose text starts as a comment.
fn of_rust(text: &str) -> Option<Comments> {
    let mut found = Comments::default();
    let mut at = 0;
    let mut count = 0_usize;
    let gap = |from: usize, to: usize, comments: &mut Vec<Range<usize>>| -> Option<()> {
        let mut at = from;
        while at < to {
            let rest = text.get(at..to)?;
            let skipped = rest.len() - rest.trim_start().len();
            at += skipped;
            let rest = &rest[skipped..];
            if rest.is_empty() {
                break;
            }
            let length = comment_length(rest)?;
            comments.push(at..at + length);
            at += length;
        }
        Some(())
    };
    let mut levels = vec![TokenStream::from_str(text).ok()?.into_iter()];
    let mut closes: Vec<Range<usize>> = Vec::new();
    while let Some(level) = levels.last_mut() {
        let (range, inside) = match level.next() {
            Some(TokenTree::Group(group)) => {
                let open = group.span_open().byte_range();
                let close = group.span_close().byte_range();
                (open, Some((group.stream(), close)))
            }
            Some(token) => (token.span().byte_range(), None),
            None => {
                levels.pop();
                match closes.pop() {
                    Some(close) => (close, None),
                    None => break,
                }
            }
        };
        count += 1;
        if count > TOKENS {
            return None;
        }
        // The parts of one doc comment have the range of the comment.
        if range.start >= at {
            gap(at, range.start, &mut found.comments)?;
            let token = text.get(range.clone())?;
            if token.starts_with("//") || token.starts_with("/*") {
                found.comments.push(range.clone());
            } else if token.contains('\n') {
                found.solid.push(range.clone());
            }
            at = range.end;
        }
        if let Some((stream, close)) = inside {
            levels.push(stream.into_iter());
            closes.push(close);
        }
    }
    gap(at, text.len(), &mut found.comments)?;
    Some(found)
}

/// The length of the comment at the start of a text; `None` for another
/// thing.
fn comment_length(text: &str) -> Option<usize> {
    if text.starts_with("//") {
        return Some(text.find('\n').unwrap_or(text.len()));
    }
    let bytes = text.as_bytes();
    if !text.starts_with("/*") {
        return None;
    }
    let (mut at, mut depth) = (0, 0_usize);
    while at + 1 < bytes.len() {
        match (bytes[at], bytes[at + 1]) {
            (b'/', b'*') => {
                depth += 1;
                at += 2;
            }
            (b'*', b'/') => {
                depth -= 1;
                at += 2;
                if depth == 0 {
                    return Some(at);
                }
            }
            _ => at += 1,
        }
    }
    None
}

/// A `#` of a TOML text that is in no key and no value starts a comment.
fn of_toml(text: &str) -> Option<Comments> {
    let document = Document::parse(text).ok()?;
    let mut leaves = Vec::new();
    table(document.as_table(), &mut leaves);
    leaves.sort_by_key(|range| range.start);
    let mut found = Comments::default();
    let mut at = 0;
    let mut leaves = leaves.into_iter().peekable();
    while let Some(sign) = text[at..].find('#').map(|sign| at + sign) {
        while leaves.peek().is_some_and(|leaf| leaf.end <= sign) {
            leaves.next();
        }
        if let Some(leaf) = leaves.peek().filter(|leaf| leaf.start <= sign) {
            at = leaf.end;
            continue;
        }
        at = text[sign..].find('\n').map_or(text.len(), |end| sign + end);
        found.comments.push(sign..at);
    }
    let mut leaves = Vec::new();
    table(document.as_table(), &mut leaves);
    leaves.sort_by_key(|range| range.start);
    leaves.retain(|leaf| text[leaf.clone()].contains('\n'));
    found.solid = leaves;
    Some(found)
}

fn table(table: &Table, leaves: &mut Vec<Range<usize>>) {
    for (name, item) in table.iter() {
        leaves.extend(table.key(name).and_then(toml_edit::Key::span));
        match item {
            Item::Table(inside) => self::table(inside, leaves),
            Item::ArrayOfTables(list) => list.iter().for_each(|item| self::table(item, leaves)),
            Item::Value(inside) => value(inside, leaves),
            Item::None => {}
        }
    }
}

fn value(item: &Value, leaves: &mut Vec<Range<usize>>) {
    match item {
        Value::Array(list) => list.iter().for_each(|item| value(item, leaves)),
        Value::InlineTable(inside) => {
            for (name, item) in inside.iter() {
                leaves.extend(inside.key(name).and_then(toml_edit::Key::span));
                value(item, leaves);
            }
        }
        leaf => leaves.extend(leaf.span()),
    }
}

#[cfg(test)]
mod tests {
    use super::comments;

    fn rest(path: &str, text: &str) -> Option<String> {
        let found = comments(path, text)?;
        let mut out = text.to_owned();
        for range in found.comments.into_iter().rev() {
            out.replace_range(range, "");
        }
        Some(out)
    }

    #[test]
    fn each_comment_of_rust_goes() {
        let text = "#!/usr/bin/env x\n//! The é crate.\n//! More.\n\n// a\n/// Doc.\n#[doc = \"kept\"]\nfn a() {\n    let b = \"// no\n\ncomment\"; /* c /* d */ */ let c = r#\"/* no */\"#; // e\n    /** f */ m!(/* g */ 'x' /' ');\n}\n// end";
        assert_eq!(
            rest("a.rs", text).as_deref(),
            Some(
                "#!/usr/bin/env x\n\n\n\n\n\n#[doc = \"kept\"]\nfn a() {\n    let b = \"// no\n\ncomment\";  let c = r#\"/* no */\"#; \n     m!( 'x' /' ');\n}\n"
            )
        );
        let solid = comments("a.rs", text).expect("tokens").solid;
        assert!(
            solid
                .iter()
                .any(|range| text[range.clone()].contains("no\n\n"))
        );
        assert_eq!(rest("a.rs", "fn a() {"), None);
        assert_eq!(rest("a.rs", "").as_deref(), Some(""));
    }

    #[test]
    fn a_comment_of_toml_is_in_no_text() {
        let text = "# a\n[package] # b\nname = \"x # no\"\n\"k#1\" = [ # c\n  1, # d\n  '#', # e\n]\nt = { a = \"#\" } # f\nm = \"\"\"\n# no\n\n\"\"\"\n[[bin]]\nname = 'y' # g\n";
        assert_eq!(
            rest("Cargo.toml", text).as_deref(),
            Some(
                "\n[package] \nname = \"x # no\"\n\"k#1\" = [ \n  1, \n  '#', \n]\nt = { a = \"#\" } \nm = \"\"\"\n# no\n\n\"\"\"\n[[bin]]\nname = 'y' \n"
            )
        );
        assert_eq!(rest("a.toml", "a = "), None);
    }
}
