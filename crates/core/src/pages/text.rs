//! Text from the code in a page (09a, "A YAML string"; 09c, "Links",
//! "Text from the code"): the code span, the YAML string, the summary on
//! one line, the targets of the links and the quote of a doc comment.

use std::fmt::Write as _;

use ikarita_model::Place;

/// The word of an empty text, in place of a code span.
const EMPTY: &str = "(empty)";

/// The code span of a text (09c, "Text from the code", 1).
pub(crate) fn code_span(text: &str) -> String {
    // An empty code span is not a code span in CommonMark.
    if text.is_empty() {
        return EMPTY.to_owned();
    }
    // Most texts need no change, no longer fence and no padding: one pass
    // on the bytes finds them (the bytes of a character that is not ASCII
    // are all 0x80 or more).
    let plain = !text.starts_with(' ')
        && !text.ends_with(' ')
        && !text
            .bytes()
            .any(|byte| byte <= 0x1f || byte == 0x7f || byte == b'`');
    if plain {
        return format!("`{text}`");
    }
    let text: String = text
        .chars()
        .map(|c| {
            if c <= '\u{1f}' || c == '\u{7f}' {
                '\u{fffd}'
            } else {
                c
            }
        })
        .collect();
    let mut longest = 0;
    let mut run = 0;
    for c in text.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let fence = "`".repeat(longest + 1);
    // A text of only spaces needs no padding: CommonMark removes the
    // padding only when the text has a character that is not a space.
    let only_spaces = text.bytes().all(|byte| byte == b' ');
    let pad = !only_spaces && (text.starts_with(['`', ' ']) || text.ends_with(['`', ' ']));
    let space = if pad { " " } else { "" };
    format!("{fence}{space}{text}{space}{fence}")
}

/// The YAML string of a text, in double quotes (09a, "A YAML string").
pub(crate) fn yaml_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\u{0}'..='\u{1f}'
            | '\u{7f}'..='\u{9f}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{feff}'
            | '\u{fffe}'
            | '\u{ffff}' => {
                // Writing to a String cannot fail.
                let _ = write!(out, "\\u{:04X}", u32::from(c));
            }
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A summary on one line (09c, "Text from the code", 3): each line break
/// and each tab becomes one space, so that no page has a tab (09b).
pub(crate) fn one_line(text: &str) -> String {
    text.replace("\r\n", " ").replace(['\r', '\n', '\t'], " ")
}

/// The escape of the target of a link (09c, "Links"): each byte that is
/// not an ASCII letter or digit, `-`, `.`, `_`, `~`, `/`, `+` or `@` is
/// `%` and two upper case hexadecimal digits.
fn escape_target(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for &byte in path.as_bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/+@".contains(&byte) {
            out.push(char::from(byte));
        } else {
            // Writing to a String cannot fail.
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// The folders of a path from the folder of the map: each piece before the
/// last `/`.
fn folders(path: &str) -> Vec<&str> {
    let mut pieces: Vec<&str> = path.split('/').collect();
    pieces.pop();
    pieces
}

/// The relative link from the page `from` to the page `to`, both from
/// the folder of the map (09c, "Links": to a page).
pub(crate) fn page_target(from: &str, to: &str) -> String {
    let source = folders(from);
    let target = folders(to);
    let common = source
        .iter()
        .zip(&target)
        .take_while(|(a, b)| a == b)
        .count();
    let mut out = "../".repeat(source.len() - common);
    let rest: Vec<&str> = to.split('/').skip(common).collect();
    out.push_str(&rest.join("/"));
    out
}

/// The link `[<text>](<target>)` to a page.
pub(crate) fn page_link(text: &str, from: &str, to: &str) -> String {
    format!("[{text}]({})", page_target(from, to))
}

/// The code link from the page `from` to a place of the code (09c,
/// "Links": to a file, a line, the escape and the text of a code link).
pub(crate) fn code_link(from: &str, place: &Place) -> String {
    let (text, target) = code_link_parts(place);
    format!("[{text}]({}{target})", code_prefix(from))
}

/// The part of a code link that is the same on each page: its text, and
/// its target after the `../` of `code_prefix`.
pub(crate) fn code_link_parts(place: &Place) -> (String, String) {
    let mut target = escape_target(&place.path);
    let text = match place.line {
        Some(line) => {
            let _ = write!(target, "#L{line}");
            code_span(&format!("{}:{line}", place.path))
        }
        None => code_span(&place.path),
    };
    (text, target)
}

/// The start of the target of each code link of the page `from`: the
/// `../` up to the root of the repository.
pub(crate) fn code_prefix(from: &str) -> String {
    "../".repeat(folders(from).len() + 2)
}

/// A fence of a fenced code block: its character and its length.
#[derive(Clone, Copy)]
struct Fence {
    character: char,
    length: usize,
}

/// The fence that a line opens or closes: after at most 3 spaces, at
/// least three `` ` `` or three `~`, and for `` ` `` no `` ` `` after
/// them; and the text after the fence.
fn fence_of(line: &str) -> Option<(Fence, &str)> {
    let rest = line.trim_start_matches(' ');
    if line.len() - rest.len() > 3 {
        return None;
    }
    let character = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let length = rest.chars().take_while(|c| *c == character).count();
    let after = &rest[length..];
    // A backtick fence has no backtick after it (CommonMark).
    if length < 3 || (character == '`' && after.contains('`')) {
        return None;
    }
    Some((Fence { character, length }, after))
}

/// The tabs of a line as spaces, to the next column that is a multiple
/// of 4.
fn expand_tabs(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut column = 0;
    for c in line.chars() {
        if c == '\t' {
            let spaces = 4 - column % 4;
            out.push_str(&" ".repeat(spaces));
            column += spaces;
        } else {
            out.push(c);
            column += 1;
        }
    }
    out
}

/// A heading line two levels deeper, to at most six `#` (09c, step 3).
fn deeper_heading(line: &str) -> Option<String> {
    let rest = line.trim_start_matches(' ');
    let indent = line.len() - rest.len();
    if indent > 3 {
        return None;
    }
    let hashes = rest.bytes().take_while(|byte| *byte == b'#').count();
    let after = &rest[hashes..];
    if !(1..=6).contains(&hashes) || !(after.is_empty() || after.starts_with(' ')) {
        return None;
    }
    let deeper = (hashes + 2).min(6);
    Some(format!("{}{}{after}", &line[..indent], "#".repeat(deeper)))
}

/// The block quote of the text of a doc comment (09c, "The quote of a doc
/// comment"), one line for each item, with no line end.
pub(crate) fn quote(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut open: Option<Fence> = None;
    for line in text.split('\n') {
        let line = expand_tabs(line);
        match open {
            Some(fence) => {
                let closes = fence_of(&line).is_some_and(|(other, rest)| {
                    other.character == fence.character
                        && other.length >= fence.length
                        && rest.trim_matches(' ').is_empty()
                });
                if closes {
                    open = None;
                }
                lines.push(line);
            }
            None => {
                if let Some((fence, _)) = fence_of(&line) {
                    open = Some(fence);
                    lines.push(line);
                } else {
                    lines.push(deeper_heading(&line).unwrap_or(line));
                }
            }
        }
    }
    if let Some(fence) = open {
        lines.push(fence.character.to_string().repeat(fence.length));
    }
    lines
        .into_iter()
        .map(|line| {
            let line = line.trim_end_matches(' ');
            if line.is_empty() {
                ">".to_owned()
            } else {
                format!("> {line}")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
