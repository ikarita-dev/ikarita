//! The parts of a Rust file where the name can be (16a): a path of a crate
//! of the workspace (`<name>_model::NAME`), or a crate name after `use` or
//! `extern crate` (`use <name>_model;`, `use <name>_core as core;`). In
//! code or in a comment; never inside a string literal.

use std::ops::Range;

/// The byte spans of `text` where the name can be. `needle` is the name in
/// small letters.
pub fn allowed_spans(text: &str, needle: &str) -> Vec<Range<usize>> {
    let strings = string_spans(text);
    crate_names(text, needle)
        .into_iter()
        .filter(|span| {
            !strings
                .iter()
                .any(|s| s.start < span.end && span.start < s.end)
        })
        .collect()
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// The spans of the crate names `<needle>` (the package of the binary,
/// D62) and `<needle>_<word>` that are a crate path or a crate name after
/// `use` or `extern crate`.
fn crate_names(text: &str, needle: &str) -> Vec<Range<usize>> {
    let bytes = text.as_bytes();
    let mut spans = Vec::new();
    for (at, _) in text.match_indices(needle) {
        if at > 0 && is_word(bytes[at - 1]) {
            continue;
        }
        let after = at + needle.len();
        let end = if bytes.get(after) == Some(&b'_') {
            let tail = bytes[after + 1..]
                .iter()
                .take_while(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || **b == b'_')
                .count();
            if tail == 0 {
                continue;
            }
            after + 1 + tail
        } else {
            after
        };
        if bytes.get(end).is_some_and(|b| is_word(*b)) {
            continue;
        }
        let rest = &text[end..];
        let is_path = rest.trim_start().starts_with("::");
        if is_path || (after_use(text, at) && ends_a_use(rest)) {
            spans.push(at..end);
        }
    }
    spans
}

/// The text before `at`, on its line, ends with `use` or `extern crate`.
fn after_use(text: &str, at: usize) -> bool {
    let line_start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let words: Vec<&str> = text[line_start..at].split_whitespace().collect();
    matches!(words.as_slice(), [.., "use"] | [.., "extern", "crate"])
}

/// The text after a crate name ends the item: `;`, ` as `, or the end of
/// the line.
fn ends_a_use(rest: &str) -> bool {
    let line = rest.split('\n').next().unwrap_or(rest);
    let trimmed = line.trim_start();
    let has_space = trimmed.len() < line.len();
    trimmed.trim_end().is_empty()
        || line.starts_with(';')
        || (has_space && (trimmed.starts_with("as ") || trimmed.starts_with("as\t")))
}

/// The spans of the string literals of a Rust file: `"…"`, `b"…"`, `c"…"`
/// and the raw forms `r"…"`, `r#"…"#`. Comments and character literals
/// are read too, so that a quote in them does not start a string.
fn string_spans(text: &str) -> Vec<Range<usize>> {
    let bytes = text.as_bytes();
    let mut spans = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                i = text[i..].find('\n').map_or(bytes.len(), |n| i + n);
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => i = block_comment_end(bytes, i),
            b'"' => {
                let end = string_end(bytes, i + 1);
                spans.push(i..end);
                i = end;
            }
            b'r' if starts_raw(bytes, i) => {
                let hashes = bytes[i + 1..].iter().take_while(|b| **b == b'#').count();
                let body = i + 1 + hashes + 1;
                let mut close = b"\"".to_vec();
                close.extend(std::iter::repeat_n(b'#', hashes));
                let end = find(bytes, body, &close).map_or(bytes.len(), |n| n + close.len());
                spans.push(i..end);
                i = end;
            }
            b'\'' => i = char_end(bytes, i),
            b if is_word(b) => {
                // Skip the rest of a word, so that the `r` of `bar"` or of
                // `for` never starts a raw string.
                i += 1;
                while i < bytes.len() && is_word(bytes[i]) && !starts_raw(bytes, i) {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    spans
}

/// An `r` at `i` starts a raw string: it starts a word (or follows the `b`
/// or `c` that starts one), and `#`… `"` come after it.
fn starts_raw(bytes: &[u8], i: usize) -> bool {
    let starts_word = match i {
        0 => true,
        1 => !is_word(bytes[0]) || matches!(bytes[0], b'b' | b'c'),
        _ => {
            !is_word(bytes[i - 1])
                || (matches!(bytes[i - 1], b'b' | b'c') && !is_word(bytes[i - 2]))
        }
    };
    let hashes = bytes[i + 1..].iter().take_while(|b| **b == b'#').count();
    starts_word && bytes[i] == b'r' && bytes.get(i + 1 + hashes) == Some(&b'"')
}

/// The index after the closing quote of a string whose body starts at
/// `from`.
fn string_end(bytes: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return i + 1,
            _ => i += 1,
        }
    }
    bytes.len()
}

fn block_comment_end(bytes: &[u8], from: usize) -> usize {
    let mut depth = 0;
    let mut i = from;
    while i + 1 < bytes.len() {
        match (bytes[i], bytes[i + 1]) {
            (b'/', b'*') => {
                depth += 1;
                i += 2;
            }
            (b'*', b'/') => {
                depth -= 1;
                i += 2;
                if depth == 0 {
                    return i;
                }
            }
            _ => i += 1,
        }
    }
    bytes.len()
}

/// The index after a character literal at `from`, or after the `'` of a
/// lifetime.
fn char_end(bytes: &[u8], from: usize) -> usize {
    if bytes.get(from + 1) == Some(&b'\\') {
        return find(bytes, from + 3, b"'").map_or(bytes.len(), |n| n + 1);
    }
    // One character (one to four bytes of UTF-8), then `'`.
    let width = match bytes.get(from + 1) {
        Some(b) if *b >= 0xF0 => 4,
        Some(b) if *b >= 0xE0 => 3,
        Some(b) if *b >= 0xC0 => 2,
        _ => 1,
    };
    if bytes.get(from + 1 + width) == Some(&b'\'') {
        from + 2 + width
    } else {
        from + 1
    }
}

fn find(bytes: &[u8], from: usize, pattern: &[u8]) -> Option<usize> {
    bytes
        .get(from..)?
        .windows(pattern.len())
        .position(|w| w == pattern)
        .map(|n| from + n)
}
