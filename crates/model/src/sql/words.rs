//! The words of an SQL text: the names with no quotes and no schema, and
//! the signs. The texts in quotes and the comments give nothing.

use std::ops::Range;

use crate::HOLE;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Word {
    /// A name or a word of SQL; `true` for a name in quotes.
    Name(String, bool),
    Sign(char),
    /// A text or a number.
    Value,
}

impl Word {
    /// True for this word of SQL.
    pub(super) fn is(&self, own: &str) -> bool {
        matches!(self, Word::Name(name, false) if name.eq_ignore_ascii_case(own))
    }

    pub(super) fn name(&self) -> Option<&str> {
        match self {
            Word::Name(name, _) => Some(name),
            _ => None,
        }
    }
}

fn is_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$' || c == HOLE
}

pub(super) fn words(text: &str) -> Vec<Word> {
    placed(text).0
}

/// The words and, for each one, its bytes in the text.
pub(super) fn placed(text: &str) -> (Vec<Word>, Vec<Range<usize>>) {
    let mut words: Vec<Word> = Vec::new();
    let mut places: Vec<Range<usize>> = Vec::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let start = text.len() - rest.len();
        let after = &rest[first.len_utf8()..];
        rest = match first {
            c if c.is_whitespace() => after,
            '-' if after.starts_with('-') => end(after, "\n"),
            '/' if after.starts_with('*') => end(after, "*/"),
            '\'' => {
                words.push(Word::Value);
                end(after, "'")
            }
            '"' | '`' | '[' => {
                let close = if first == '[' { ']' } else { first };
                let Some((name, after)) = after.split_once(close) else {
                    return (words, places);
                };
                push(&mut words, name, true);
                after
            }
            // `$1` and `:id` are values.
            '$' | ':' | '?' | '@' => {
                words.push(Word::Value);
                after.trim_start_matches(is_name)
            }
            c if c.is_ascii_digit() => {
                words.push(Word::Value);
                after.trim_start_matches(is_name)
            }
            c if is_name(c) => {
                let after = rest.trim_start_matches(is_name);
                push(&mut words, &rest[..rest.len() - after.len()], false);
                after
            }
            c => {
                words.push(Word::Sign(c));
                after
            }
        };
        // `shop.books` is one word.
        let end = text.len() - rest.len();
        if places.len() > words.len() {
            places.truncate(words.len());
            places[words.len() - 1].end = end;
        } else if places.len() < words.len() {
            places.push(start..end);
        }
    }
    (words, places)
}

/// The text after the next `close`.
fn end<'t>(text: &'t str, close: &str) -> &'t str {
    text.split_once(close).map_or("", |(_, rest)| rest)
}

/// Adds a name; `shop.books` is one name, `books`.
fn push(words: &mut Vec<Word>, name: &str, quoted: bool) {
    let after_dot = matches!(words.as_slice(), [.., Word::Name(..), Word::Sign('.')]);
    if after_dot {
        words.truncate(words.len() - 2);
    }
    words.push(Word::Name(name.to_owned(), quoted || after_dot));
}
