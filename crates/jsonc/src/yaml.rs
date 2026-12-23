//! A small reader of the YAML of the schedule files (27e, "Jobs from
//! declared schedules"; D418, D470): `config/recurring.yml`,
//! `config/schedule.yml` and `config/sidekiq.yml`. It reads block mappings
//! of plain or quoted texts, with the line of each key, and the routes of
//! Symfony (31e). A sequence of texts is a list, and a flow form that ends
//! on its line (`[GET, HEAD]`, `{ path: /x }`) is read. A block text (`|`,
//! `>`) and a sequence of other values are `Other`. An anchor, an alias, a merge key, a tag, ERB (`<%`), a second
//! document, a flow form over several lines, a text over several lines or
//! a tab in the indentation make the file one that cannot be read. No YAML
//! library (16d).

use serde::{Deserialize, Serialize};

/// The deepest mapping that the reader reads.
const DEPTH: usize = 8;

/// One key of a mapping, with its line (from 1) and its value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub key: String,
    pub line: u32,
    pub value: Value,
}

/// The value of a key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Value {
    Text(String),
    Map(Vec<Entry>),
    /// A sequence of plain or quoted texts, as a block or on one line.
    List(Vec<String>),
    /// Another sequence, a block text or another flow form: not read.
    Other,
}

impl Entry {
    /// The key without the colon of a Ruby symbol (`:schedule:` of
    /// Sidekiq is the key `:schedule`).
    #[must_use]
    pub fn name(&self) -> &str {
        self.key.strip_prefix(':').unwrap_or(&self.key)
    }
}

/// The text of the key `name` of a mapping, if it is a text.
#[must_use]
pub fn text<'a>(map: &'a [Entry], name: &str) -> Option<&'a str> {
    map.iter()
        .rev()
        .find(|entry| entry.name() == name)
        .and_then(|entry| match &entry.value {
            Value::Text(text) => Some(text.as_str()),
            _ => None,
        })
}

/// The mapping of the key `name` of a mapping, if it is one.
#[must_use]
pub fn map<'a>(map: &'a [Entry], name: &str) -> Option<&'a [Entry]> {
    map.iter()
        .rev()
        .find(|entry| entry.name() == name)
        .and_then(|entry| match &entry.value {
            Value::Map(inner) => Some(inner.as_slice()),
            _ => None,
        })
}

/// One line with content: its indentation, its text and its line.
struct Line<'s> {
    indent: usize,
    text: &'s str,
    line: u32,
}

/// The top mapping of a file; `None` for a file that the reader cannot
/// read. An empty file is an empty mapping.
#[must_use]
pub fn read(source: &str) -> Option<Vec<Entry>> {
    let mut lines: Vec<Line<'_>> = Vec::new();
    for (at, raw) in source.lines().enumerate() {
        let body = raw.trim_start_matches(' ');
        if body.starts_with('\t') || raw.contains("<%") {
            return None;
        }
        let text = cut_comment(body).trim_end();
        if text.is_empty() {
            continue;
        }
        let line = u32::try_from(at + 1).unwrap_or(u32::MAX);
        if text == "---" && lines.is_empty() {
            continue;
        }
        if text.starts_with("---") || text == "..." || text.starts_with('%') {
            return None;
        }
        lines.push(Line {
            indent: raw.len() - body.len(),
            text,
            line,
        });
    }
    let mut at = 0;
    let top = mapping(&lines, &mut at, 0, 0)?;
    (at == lines.len()).then_some(top)
}

/// The mapping of the lines from `at` with the indentation `indent`.
fn mapping(lines: &[Line<'_>], at: &mut usize, indent: usize, depth: usize) -> Option<Vec<Entry>> {
    if depth > DEPTH {
        return None;
    }
    let mut entries = Vec::new();
    while let Some(line) = lines.get(*at) {
        if line.indent < indent {
            break;
        }
        if line.indent > indent || line.text.starts_with("- ") || line.text == "-" {
            return None;
        }
        let (key, rest) = split_key(line.text)?;
        if key == "<<" {
            return None;
        }
        *at += 1;
        let rest = rest.trim();
        let value = if rest.is_empty() {
            match lines.get(*at) {
                Some(next) if next.text.starts_with('-') && next.indent >= indent => {
                    let from = *at;
                    skip(lines, at, indent, true);
                    texts(&lines[from..*at])
                }
                Some(next) if next.indent > indent => {
                    Value::Map(mapping(lines, at, next.indent, depth + 1)?)
                }
                _ => Value::Text(String::new()),
            }
        } else if rest.starts_with(['|', '>']) {
            skip(lines, at, indent, false);
            Value::Other
        } else if rest.starts_with(['[', '{']) {
            if !closed(rest) {
                return None;
            }
            flow(rest, line.line, depth + 1)
        } else {
            let value = scalar(rest)?;
            if lines.get(*at).is_some_and(|next| next.indent > indent) {
                return None;
            }
            Value::Text(value)
        };
        entries.push(Entry {
            key,
            line: line.line,
            value,
        });
    }
    Some(entries)
}

/// The value of a block sequence: a list when each item is one text.
fn texts(lines: &[Line<'_>]) -> Value {
    lines
        .iter()
        .map(|line| {
            let item = line.text.strip_prefix("- ")?.trim();
            let plain = !item.starts_with(['[', '{', '&', '*', '!', '|', '>', '-']);
            (plain && split_key(item).is_none()).then(|| scalar(item))?
        })
        .collect::<Option<Vec<_>>>()
        .map_or(Value::Other, Value::List)
}

/// The value of a flow form on one line, whose brackets close.
fn flow(text: &str, line: u32, depth: usize) -> Value {
    let inner = |open: char, close: char| text.strip_prefix(open)?.strip_suffix(close);
    if depth > DEPTH {
        return Value::Other;
    }
    if let Some(items) = inner('[', ']') {
        return pieces(items)
            .into_iter()
            .map(|item| (!item.starts_with(['[', '{'])).then(|| scalar(item))?)
            .collect::<Option<Vec<_>>>()
            .map_or(Value::Other, Value::List);
    }
    let Some(items) = inner('{', '}') else {
        return Value::Other;
    };
    pieces(items)
        .into_iter()
        .map(|item| {
            let (key, rest) = split_key(item)?;
            let rest = rest.trim();
            let value = if rest.starts_with(['[', '{']) {
                flow(rest, line, depth + 1)
            } else {
                Value::Text(scalar(rest)?)
            };
            Some(Entry { key, line, value })
        })
        .collect::<Option<Vec<_>>>()
        .map_or(Value::Other, Value::Map)
}

/// The items between the commas of a flow form, outside quotes and inner
/// brackets.
fn pieces(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut depth = 0usize;
    let mut quote: Option<char> = None;
    let mut from = 0;
    for (at, c) in text.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '[' | '{') => depth += 1,
            (None, ']' | '}') => depth = depth.saturating_sub(1),
            (None, ',') if depth == 0 => {
                found.push(&text[from..at]);
                from = at + 1;
            }
            _ => {}
        }
    }
    found.push(&text[from..]);
    found
        .into_iter()
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .collect()
}

/// Skips the lines of a value that the reader does not read: each line
/// more indented than its key, and in a sequence also each item at the
/// indentation of the key.
fn skip(lines: &[Line<'_>], at: &mut usize, indent: usize, sequence: bool) {
    while let Some(line) = lines.get(*at) {
        let item = sequence && line.indent == indent && line.text.starts_with('-');
        if line.indent <= indent && !item {
            break;
        }
        *at += 1;
    }
}

/// The key and the rest of a line `key: value`; `None` when the line is
/// no such pair, or has an anchor, an alias or a tag.
fn split_key(text: &str) -> Option<(String, &str)> {
    let (key, rest) = if text.starts_with(['"', '\'']) {
        let end = quoted_end(text)?;
        let rest = text[end..].strip_prefix(':')?;
        (scalar(&text[..end])?, rest)
    } else {
        let at = text
            .match_indices(':')
            .map(|(at, _)| at)
            .find(|at| text[at + 1..].is_empty() || text[at + 1..].starts_with(' '))?;
        (text[..at].trim().to_owned(), &text[at + 1..])
    };
    if key.is_empty() || key.starts_with(['&', '*', '!', '?', '[', '{']) {
        return None;
    }
    let rest_start = rest.trim_start();
    if rest_start.starts_with(['&', '*', '!']) {
        return None;
    }
    Some((key, rest))
}

/// The end (after the closing quote) of a quoted text at the start.
fn quoted_end(text: &str) -> Option<usize> {
    let quote = text.chars().next()?;
    let mut chars = text.char_indices().skip(1).peekable();
    while let Some((at, c)) = chars.next() {
        if quote == '"' && c == '\\' {
            chars.next();
        } else if c == quote {
            if quote == '\'' && chars.peek().is_some_and(|(_, next)| *next == '\'') {
                chars.next();
                continue;
            }
            return Some(at + 1);
        }
    }
    None
}

/// The value of a plain or quoted text; `None` when a quoted text does
/// not end on its line, or has text after its end.
fn scalar(text: &str) -> Option<String> {
    let Some(quote) = text.chars().next().filter(|c| matches!(c, '"' | '\'')) else {
        return Some(text.to_owned());
    };
    let end = quoted_end(text)?;
    if !text[end..].trim().is_empty() {
        return None;
    }
    let inner = &text[1..end - 1];
    Some(if quote == '\'' {
        inner.replace("''", "'")
    } else {
        inner.replace("\\\"", "\"").replace("\\\\", "\\")
    })
}

/// True when the brackets of a flow form close on its line.
fn closed(text: &str) -> bool {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    for c in text.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '[' | '{') => depth += 1,
            (None, ']' | '}') => depth -= 1,
            _ => {}
        }
    }
    depth == 0 && quote.is_none()
}

/// The text before a comment: a `#` at the start or after a space,
/// outside quotes.
fn cut_comment(text: &str) -> &str {
    let mut quote: Option<char> = None;
    let mut before = ' ';
    for (at, c) in text.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') if before == ' ' || before == ':' => quote = Some(c),
            (None, '#') if before == ' ' => return &text[..at],
            _ => {}
        }
        before = c;
    }
    text
}

#[cfg(test)]
mod tests;
