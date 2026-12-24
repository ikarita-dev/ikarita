//! The plain text of an HTML block of a Markdown file (34a, "HTML"): its
//! tags, its comments and its scripts are left out. The result is text
//! only; a block with only images and tags gives nothing. One pass from
//! the start to the end, so a hostile block costs no more than its length.

use serde_json::{Value, json};

/// The tags that end a line of text.
const LINES: [&str; 16] = [
    "p", "div", "br", "li", "ul", "ol", "tr", "table", "summary", "details", "section", "dt", "dd",
    "hr", "pre", "center",
];

/// The nodes of the block: a paragraph or a heading for each line of text.
pub fn blocks(html: &str) -> Vec<Value> {
    let mut nodes = Vec::new();
    let mut line = String::new();
    let mut name = "p".to_owned();
    let mut finish = |line: &mut String, name: &str| {
        let words = decoded(line);
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        if !words.is_empty() {
            nodes.push(json!([name, words]));
        }
        line.clear();
    };
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        line.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        if let Some(comment) = after.strip_prefix("!--") {
            rest = comment.split_once("-->").map_or("", |(_, rest)| rest);
            continue;
        }
        if !after.starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?')) {
            line.push('<');
            rest = after;
            continue;
        }
        let end = tag_end(after);
        let (closes, tag) = tag_name(&after[..end]);
        rest = after.get(end + 1..).unwrap_or_default();
        let is_heading =
            tag.len() == 2 && tag.starts_with('h') && matches!(tag.as_bytes()[1], b'1'..=b'6');
        if is_heading {
            finish(&mut line, &name);
            name = if closes { "p".to_owned() } else { tag };
        } else if LINES.contains(&tag.as_str()) {
            finish(&mut line, &name);
        } else if matches!(tag.as_str(), "td" | "th") {
            line.push(' ');
        } else if !closes && matches!(tag.as_str(), "script" | "style") {
            rest = after_element(rest, &tag);
        }
    }
    line.push_str(rest);
    finish(&mut line, &name);
    nodes
}

/// The place of the `>` that ends a tag, not one in a quoted value; the end
/// of the text when there is none.
fn tag_end(tag: &str) -> usize {
    let mut quote = None;
    let mut before = b' ';
    for (at, byte) in tag.bytes().enumerate() {
        match (quote, byte) {
            (None, b'>') => return at,
            (None, b'"' | b'\'') if before == b'=' => quote = Some(byte),
            (Some(open), byte) if open == byte => quote = None,
            _ => {}
        }
        before = byte;
    }
    tag.len()
}

/// If the tag closes an element, and its name in lower case.
fn tag_name(tag: &str) -> (bool, String) {
    let closes = tag.starts_with('/');
    let name = tag.trim_start_matches('/');
    let end = name
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(name.len());
    (closes, name[..end].to_ascii_lowercase())
}

/// The text after the end tag of a script or a style.
fn after_element<'a>(text: &'a str, tag: &str) -> &'a str {
    let mut from = 0;
    while let Some(at) = text[from..].find("</") {
        from += at + 2;
        let is_end = text
            .get(from..from + tag.len())
            .is_some_and(|name| name.eq_ignore_ascii_case(tag));
        if is_end {
            return text[from..].split_once('>').map_or("", |(_, rest)| rest);
        }
    }
    ""
}

/// The text with the usual character references decoded.
fn decoded(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        // A reference is short: no search to the end for each `&`.
        let end = rest.bytes().take(12).position(|byte| byte == b';');
        match end.and_then(|end| Some((end, character(&rest[1..end])?))) {
            Some((end, c)) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

fn character(name: &str) -> Option<char> {
    let number = |digits: &str, radix| {
        u32::from_str_radix(digits, radix)
            .ok()
            .and_then(char::from_u32)
            .filter(|c| !c.is_control())
    };
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some(' '),
        "copy" => Some('©'),
        "middot" => Some('·'),
        "bull" => Some('•'),
        "mdash" => Some('—'),
        "ndash" => Some('–'),
        "hellip" => Some('…'),
        _ => match name.strip_prefix('#')? {
            hex if hex.starts_with(['x', 'X']) => number(&hex[1..], 16),
            digits => number(digits, 10),
        },
    }
}
