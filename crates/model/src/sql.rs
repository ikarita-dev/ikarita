//! The tables of an SQL text (33d, "The tables"): the names that a
//! statement reads and writes, and the tables that `CREATE TABLE` makes.
//! The readers of each language that writes SQL as text use it.

use crate::{HOLE, TableAccess};

mod columns;
mod in_text;
mod keys;
mod made;
mod missing;
pub use made::comment_above;
pub use missing::{not_made, sure_tables};
mod relations;
mod schema;
mod words;

pub use schema::{Schema, is_not_schema, is_schema_file, makes_tables, schema_files, without_down};

use words::{Word, words};

/// One table that a text names.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Named {
    pub table: String,
    pub access: TableAccess,
}

/// What a text says about tables.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tables {
    pub named: Vec<Named>,
    /// True when a name is not a fixed text.
    pub open: bool,
    /// True when the text starts with a word that starts a statement.
    pub complete: bool,
}

/// True when the words start with these ones.
fn starts(words: &[Word], own: &[&str]) -> bool {
    words.len() >= own.len() && words.iter().zip(own).all(|(word, own)| word.is(own))
}

/// The place after the words of the list.
fn skip(words: &[Word], mut at: usize, own: &[&str]) -> usize {
    while words
        .get(at)
        .is_some_and(|word| own.iter().any(|own| word.is(own)))
    {
        at += 1;
    }
    at
}

fn name(words: &[Word], at: usize) -> Option<&str> {
    words.get(at)?.name()
}

/// The words that end the name of a table and are not its short name.
const NOT_SHORT: [&str; 24] = [
    "where",
    "join",
    "left",
    "right",
    "inner",
    "outer",
    "full",
    "cross",
    "natural",
    "on",
    "order",
    "group",
    "having",
    "limit",
    "offset",
    "union",
    "set",
    "values",
    "returning",
    "using",
    "for",
    "window",
    "except",
    "intersect",
];

/// The tables of a text.
pub fn tables(text: &str) -> Tables {
    let words = words(text);
    let mut found = Tables {
        complete: words.first().is_some_and(|first| {
            [
                "select", "insert", "update", "delete", "with", "replace", "merge", "truncate",
            ]
            .iter()
            .any(|own| first.is(own))
        }),
        ..Tables::default()
    };
    let own = with_names(&words);
    let mut cut = false;
    let mut add = |at: usize, access: TableAccess| {
        let Some(table) = name(&words, at) else {
            return;
        };
        if table.contains(HOLE) {
            found.open = true;
        } else if !own.iter().any(|own| own.eq_ignore_ascii_case(table)) {
            let named = Named {
                table: table.to_owned(),
                access,
            };
            if !found.named.contains(&named) {
                found.named.push(named);
            }
        }
    };
    for at in 0..words.len() {
        let rest = &words[at..];
        let before = |own: &str| at > 0 && words[at - 1].is(own);
        if rest[0].is("into") {
            add(at + 1, TableAccess::Write);
        } else if rest[0].is("truncate") {
            add(skip(&words, at + 1, &["table", "only"]), TableAccess::Write);
        } else if rest[0].is("update") && !before("for") {
            let table = skip(
                &words,
                at + 1,
                &[
                    "or", "only", "ignore", "replace", "abort", "fail", "rollback",
                ],
            );
            let sets = words
                .iter()
                .skip(table + 1)
                .take(3)
                .any(|word| word.is("set"));
            if sets && !words.get(table).is_some_and(|word| word.is("set")) {
                add(table, TableAccess::Write);
            }
        } else if rest[0].is("from") && before("delete") {
            add(skip(&words, at + 1, &["only"]), TableAccess::Write);
        } else if rest[0].is("from") || rest[0].is("join") || rest[0].is("using") {
            if before("distinct") {
                continue;
            }
            let mut table = skip(&words, at + 1, &["only", "lateral"]);
            add(table, TableAccess::Read);
            cut |= hole_after(&words, table);
            // `FROM books b, loans l`.
            while let Some(comma) = comma_after(&words, table) {
                table = skip(&words, comma + 1, &["only", "lateral"]);
                add(table, TableAccess::Read);
            }
        }
    }
    found.open |= cut;
    found
}

/// True when a part that only the running program knows follows a table: it
/// can join another one.
fn hole_after(words: &[Word], table: usize) -> bool {
    let hole = |at: usize| name(words, at).is_some_and(|own| own.contains(HOLE));
    let at = skip(words, table + 1, &["as"]);
    let is_short = words
        .get(at)
        .is_some_and(|short| short.name().is_some() && !NOT_SHORT.iter().any(|own| short.is(own)));
    !hole(table) && (hole(at) || (is_short && hole(at + 1)))
}

/// The place of the comma after a table and its short name.
fn comma_after(words: &[Word], table: usize) -> Option<usize> {
    words.get(table)?.name()?;
    let at = skip(words, table + 1, &["as"]);
    let short = words.get(at)?;
    let is_short = short.name().is_some() && !NOT_SHORT.iter().any(|own| short.is(own));
    let at = at + usize::from(is_short);
    matches!(words.get(at)?, Word::Sign(',')).then_some(at)
}

/// The names that `WITH` gives to a part of the statement.
fn with_names(words: &[Word]) -> Vec<&str> {
    if !words.iter().any(|word| word.is("with")) {
        return Vec::new();
    }
    let mut names = Vec::new();
    for (at, word) in words.iter().enumerate() {
        let open = skip(words, at + 1, &["not", "materialized"]);
        if !word.is("as") || !matches!(words.get(open), Some(Word::Sign('('))) {
            continue;
        }
        // `name AS (` or `name (a, b) AS (`.
        let mut from = at;
        if matches!(
            at.checked_sub(1).map(|at| &words[at]),
            Some(Word::Sign(')'))
        ) {
            while from > 0 && !matches!(words[from], Word::Sign('(')) {
                from -= 1;
            }
        }
        names.extend(from.checked_sub(1).and_then(|at| words[at].name()));
    }
    names
}

/// The words that start a part of an SQL statement.
const SQL: [&str; 21] = [
    "select", "insert", "update", "delete", "with", "replace", "merge", "truncate", "create",
    "alter", "drop", "from", "join", "left", "right", "inner", "outer", "full", "cross", "using",
    "union",
];

/// True when the text can be SQL: it starts with a word of SQL.
pub fn is_sql(text: &str) -> bool {
    let start = without_comments(text).trim_start_matches(['(', ' ', '\n', '\t', '\r']);
    let end = start
        .find(|c: char| !c.is_ascii_alphabetic())
        .unwrap_or(start.len());
    let word = start.get(..end).unwrap_or_default();
    SQL.iter().any(|own| own.eq_ignore_ascii_case(word))
}

/// The text after the comments at its start.
fn without_comments(mut text: &str) -> &str {
    loop {
        text = text.trim_start();
        let rest = if let Some(rest) = text.strip_prefix("--") {
            rest.split_once('\n').map(|(_, rest)| rest)
        } else if let Some(rest) = text.strip_prefix("/*") {
            rest.split_once("*/").map(|(_, rest)| rest)
        } else {
            return text;
        };
        text = rest.unwrap_or_default();
    }
}

#[cfg(test)]
mod tests;
