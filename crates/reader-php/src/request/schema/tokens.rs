//! The words, the fixed texts and the signs of a migration.

/// One token, with the byte where it starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Token<'t> {
    Word(&'t str, usize),
    /// `$name`, with the sign.
    Variable(&'t str, usize),
    /// A text between quotes or of a heredoc, as the code writes it.
    Text(&'t str, usize),
    Sign(&'t str),
}

/// The line of a byte, from 1.
pub(super) fn line_at(text: &str, start: usize) -> u32 {
    let before = text.as_bytes()[..start.min(text.len())].iter();
    u32::try_from(before.filter(|byte| **byte == b'\n').count() + 1).unwrap_or(u32::MAX)
}

pub(super) fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(first) = text[at..].chars().next() {
        let rest = &text[at..];
        let until = |end: &str| rest.find(end).map_or(rest.len(), |own| own + end.len());
        at += if rest.starts_with("/*") {
            until("*/")
        } else if rest.starts_with("//") || (first == '#' && !rest.starts_with("#[")) {
            until("\n")
        } else if let Some(len) = heredoc(rest, at, &mut found) {
            len
        } else if first == '\'' || first == '"' {
            let len = quoted(rest, first);
            let end = if rest[..len].len() > 1 && rest[..len].ends_with(first) {
                len - 1
            } else {
                len
            };
            found.push(Token::Text(&rest[1..end], at + 1));
            len
        } else if first == '$' || first == '_' || first.is_alphanumeric() {
            let len = rest[first.len_utf8()..]
                .find(|c: char| c != '_' && !c.is_alphanumeric())
                .map_or(rest.len(), |own| own + first.len_utf8());
            let own = &rest[..len];
            found.push(match first {
                '$' => Token::Variable(own, at),
                _ => Token::Word(own, at),
            });
            len
        } else {
            let two = ["::", "->", "=>", "==", "?->"];
            let sign = two.iter().find(|sign| rest.starts_with(**sign));
            let len = sign.map_or(first.len_utf8(), |sign| sign.len());
            if !first.is_whitespace() {
                found.push(Token::Sign(&rest[..len]));
            }
            len
        };
    }
    found
}

/// The length of the text between two quotes; `\'` does not end it.
fn quoted(rest: &str, quote: char) -> usize {
    let mut is_escaped = false;
    for (at, c) in rest.char_indices().skip(1) {
        if is_escaped {
            is_escaped = false;
        } else if c == '\\' {
            is_escaped = true;
        } else if c == quote {
            return at + 1;
        }
    }
    rest.len()
}

/// `<<<SQL … SQL` and `<<<'SQL' … SQL`.
fn heredoc<'t>(rest: &'t str, at: usize, found: &mut Vec<Token<'t>>) -> Option<usize> {
    let (first, body) = rest.strip_prefix("<<<")?.split_once('\n')?;
    let name = first.trim().trim_matches(['\'', '"']);
    if name.is_empty() {
        return None;
    }
    let start = rest.len() - body.len();
    let mut len = 0;
    for line in body.split_inclusive('\n') {
        let own = line.trim_start();
        if own.starts_with(name) {
            found.push(Token::Text(&body[..len], at + start));
            return Some(start + len + (line.len() - own.len()) + name.len());
        }
        len += line.len();
    }
    None
}
