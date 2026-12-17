//! The parse of `wrangler.toml` (06a, "The parse"): TOML 1.0 with
//! `toml_edit`, in its form that keeps the span of each key and value.
//! `toml_edit` refuses two equal keys and limits the depth of nesting, so
//! a hostile file gives a parse error, not a deep recursion here.

use std::ops::Range;

use toml_edit::{Document, InlineTable, Item, Key, Table};

use ikarita_jsonc::{Lines, Member, Node, ParseError, Value};

/// The tree of a TOML text. Its top is always a table.
pub(crate) fn parse(text: &str) -> Result<Node, ParseError> {
    let lines = Lines::new(text);
    let document = Document::parse(text).map_err(|error| ParseError {
        line: error.span().map(|span| lines.line(span.start)),
    })?;
    let convert = Convert { lines: &lines };
    Ok(convert.table(document.as_table(), 1))
}

struct Convert<'a> {
    lines: &'a Lines,
}

impl Convert<'_> {
    /// The line of a span, or `fallback` when the parser kept none.
    fn line(&self, span: Option<Range<usize>>, fallback: u32) -> u32 {
        span.map_or(fallback, |span| self.lines.line(span.start))
    }

    fn table(&self, table: &Table, fallback: u32) -> Node {
        let line = self.line(table.span(), fallback);
        let members = table
            .iter()
            .filter_map(|(name, _)| table.get_key_value(name))
            .map(|(key, item)| self.member(key, item, line))
            .collect();
        Node {
            line,
            value: Value::Table(members),
        }
    }

    fn inline_table(&self, table: &InlineTable, fallback: u32) -> Node {
        let line = self.line(table.span(), fallback);
        let members = table
            .iter()
            .filter_map(|(name, _)| table.get_key_value(name))
            .map(|(key, item)| self.member(key, item, line))
            .collect();
        Node {
            line,
            value: Value::Table(members),
        }
    }

    fn member(&self, key: &Key, item: &Item, fallback: u32) -> Member {
        let line = self.line(key.span(), self.line(item.span(), fallback));
        Member {
            key: key.get().to_owned(),
            line,
            node: self.item(item, line),
        }
    }

    fn item(&self, item: &Item, fallback: u32) -> Node {
        match item {
            Item::Table(table) => self.table(table, fallback),
            Item::ArrayOfTables(tables) => {
                let line = self.line(tables.span(), fallback);
                let items = tables.iter().map(|table| self.table(table, line)).collect();
                Node {
                    line,
                    value: Value::List(items),
                }
            }
            Item::Value(value) => self.value(value, fallback),
            Item::None => Node {
                line: fallback,
                value: Value::Other,
            },
        }
    }

    fn value(&self, value: &toml_edit::Value, fallback: u32) -> Node {
        let line = self.line(value.span(), fallback);
        let value = match value {
            toml_edit::Value::String(text) => Value::Text(text.value().clone()),
            toml_edit::Value::Array(array) => {
                Value::List(array.iter().map(|item| self.value(item, line)).collect())
            }
            toml_edit::Value::InlineTable(table) => return self.inline_table(table, line),
            _ => Value::Other,
        };
        Node { line, value }
    }
}

#[cfg(test)]
mod tests;
