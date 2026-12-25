//! The tables that a repository makes: its `.sql` files, and the texts with
//! `CREATE TABLE`.

use std::collections::BTreeMap;

use super::columns::{Statement, renamed};
use super::in_text::{Changed, changed_by_text};
use super::made::{Making, Own, comment_above, quoted};
use super::words::{Word, placed};
use super::{name, skip, starts as starts_with};
use crate::repo_path::folders_below;
use crate::{HOLE, Place, TableColumns};

/// The tables of a repository: each name in small letters, with the name
/// as the code writes it.
#[derive(Debug, Default)]
pub struct Schema {
    pub(super) tables: BTreeMap<String, Own>,
}

/// The folders whose SQL is not the one of the app.
const NOT_SCHEMA: [&str; 7] = [
    "tests", "test", "testdata", "fixtures", "examples", "target", "vendor",
];

/// True for an `.sql` file that can make the tables of the app: no file of
/// a test, and no file that undoes a migration.
#[must_use]
pub fn is_schema_file(path: &str) -> bool {
    path.ends_with(".sql")
        && !path.ends_with(".down.sql")
        && !path.ends_with("/down.sql")
        && !is_not_schema(path)
}

/// True for a file in a folder of tests, of examples or of other people.
#[must_use]
pub fn is_not_schema(path: &str) -> bool {
    folders_below(".", path)
        .iter()
        .any(|name| NOT_SCHEMA.contains(name))
}

/// The words of a comment that starts the part of a migration that undoes
/// it: goose, sql-migrate and dbmate.
const DOWN: [&str; 3] = ["+goose down", "+migrate down", "migrate:down"];

/// The text of a migration without the part that undoes it.
#[must_use]
pub fn without_down(text: &str) -> &str {
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        let comment = line.trim_start().strip_prefix("--").map(str::trim_start);
        let is_down = comment.is_some_and(|comment| {
            let comment = comment.to_ascii_lowercase();
            DOWN.iter().any(|own| comment.starts_with(own))
        });
        if is_down {
            return &text[..start];
        }
        start += line.len();
    }
    text
}

/// True for a text with `CREATE TABLE`, before its words are read.
pub fn makes_tables(text: &str) -> bool {
    text.as_bytes()
        .windows(5)
        .any(|own| own.eq_ignore_ascii_case(b"table"))
}

/// The files of `paths` that can make tables, in the order in which they
/// run: `2.sql` before `10.sql`.
pub fn schema_files<'p>(paths: impl Iterator<Item = &'p String>) -> Vec<&'p String> {
    let mut found: Vec<&String> = paths.filter(|path| is_schema_file(path)).collect();
    found.sort_by_cached_key(|path| in_order(path));
    found
}

/// The path with each number as long as the longest one.
fn in_order(path: &str) -> String {
    let mut out = String::new();
    let mut rest = path;
    while let Some(first) = rest.chars().next() {
        let is_digit = first.is_ascii_digit();
        let end = rest
            .find(|c: char| c.is_ascii_digit() != is_digit)
            .unwrap_or(rest.len());
        let (own, after) = rest.split_at(end);
        if is_digit {
            out.push_str(&format!("{:0>24}", own.trim_start_matches('0')));
        } else {
            out.push_str(own);
        }
        rest = after;
    }
    out
}

impl Schema {
    /// Reads the tables that a text makes, removes and renames.
    pub fn read(&mut self, text: &str) {
        self.read_at(text, &|_, _| None);
    }

    /// The same, with the place of a line of the text, from 0, that names a
    /// table.
    pub fn read_at(&mut self, text: &str, place: &dyn Fn(u32, &str) -> Option<Place>) {
        let (words, places) = placed(text);
        let place = |at: usize, name: &str| {
            let before = text.get(..places[at].start)?.matches('\n').count();
            place(u32::try_from(before).ok()?, name)
        };
        // `DO $$ … $$`: the code in it runs only when its condition is true.
        let mut is_in_code = false;
        let mut at = 0;
        while at < words.len() {
            let rest = &words[at..];
            let here = at;
            at += 1;
            if rest[0] == Word::Value {
                let own = &text[places[here].clone()];
                is_in_code ^= own.len() > 1 && own.starts_with('$') && own.ends_with('$');
                self.open_when_code_writes_sql(own);
                continue;
            }
            let statement = Statement::first(text, rest, &places[here..]);
            let start = if starts_with(rest, &["create"]) {
                1
            } else if starts_with(rest, &["drop", "table"]) {
                let mut own = skip(rest, 2, &["if", "exists"]);
                self.remove(name(rest, own));
                // `DROP TABLE a, b`.
                while rest.get(own + 1) == Some(&Word::Sign(',')) {
                    own += 2;
                    self.remove(name(rest, own));
                }
                continue;
            } else if starts_with(rest, &["comment", "on", "table"]) {
                let is_text = rest.get(4).is_some_and(|word| word.is("is"));
                if let Some(table) = name(rest, 3).filter(|_| is_text) {
                    let own = places.get(here + 5).and_then(|at| quoted(text, at.start));
                    let own = own.and_then(|own| Some((own, place(here, table)?)));
                    if let Some(table) = self.tables.get_mut(&table.to_ascii_lowercase()) {
                        table.comment = own;
                    }
                }
                continue;
            } else if starts_with(rest, &["alter", "table"]) {
                let own = skip(rest, 2, &["if", "exists", "only"]);
                let to = rest.get(own + 1..).unwrap_or_default();
                if starts_with(to, &["rename", "to"]) {
                    // The statement that made it stays.
                    let mut table = self.remove(name(rest, own)).unwrap_or_default();
                    if let (Some(columns), Some(to)) =
                        (&mut table.columns, statement.written(own + 3))
                    {
                        columns.table = renamed(&columns.table, to);
                    }
                    self.add(name(to, 2), table.makings, table.comment, table.columns);
                } else if let Some(columns) = name(rest, own)
                    .and_then(|name| self.tables.get_mut(&name.to_ascii_lowercase()))
                    .and_then(|own| own.columns.as_mut())
                {
                    let before = columns.list.clone();
                    statement.from(own + 1).change(columns);
                    columns.is_open |= is_in_code && columns.list != before;
                }
                continue;
            } else {
                continue;
            };
            let kind = skip(
                rest,
                start,
                &["unlogged", "virtual", "foreign", "or", "replace"],
            );
            if starts_with(rest.get(kind..).unwrap_or_default(), &["table"]) {
                let start = skip(rest, kind + 1, &["if", "not", "exists"]);
                let table = name(rest, start);
                let making = table.and_then(|name| {
                    Some(Making {
                        name: name.to_owned(),
                        place: place(here, name)?,
                        above: comment_above(text, places[here].start),
                    })
                });
                let mut columns = statement.from(start).made();
                if let Some(columns) = &mut columns {
                    columns.is_open |= is_in_code;
                }
                self.add(table, making.into_iter().collect(), None, columns);
            }
        }
    }

    /// Adds a table. One that exists already keeps its statements too: the
    /// code does not say which one runs.
    pub(super) fn add(
        &mut self,
        name: Option<&str>,
        makings: Vec<Making>,
        comment: Option<(String, Place)>,
        columns: Option<TableColumns>,
    ) {
        if let Some(name) = name {
            let own = self.tables.entry(name.to_ascii_lowercase()).or_default();
            own.name = name.to_owned();
            for making in makings {
                if own.makings.iter().all(|other| other.place != making.place) {
                    own.makings.push(making);
                }
            }
            own.comment = comment.or(own.comment.take());
            match (&mut own.columns, columns) {
                // The code does not say which one runs.
                (Some(own), Some(other)) => own.is_open |= other.is_open || own.list != other.list,
                (own, other) => *own = own.take().or(other),
            }
        }
    }

    /// `EXECUTE 'ALTER TABLE …'`: the code does not say if it runs.
    fn open_when_code_writes_sql(&mut self, value: &str) {
        let Some(changed) = changed_by_text(value) else {
            return;
        };
        for (name, own) in &mut self.tables {
            let is_it = match &changed {
                Changed::One(own) => own == name,
                Changed::Each => true,
            };
            if let Some(columns) = own.columns.as_mut().filter(|_| is_it) {
                columns.is_open = true;
            }
        }
    }

    /// Adds a table that the code makes with no SQL text.
    pub fn insert(&mut self, name: &str) {
        self.add(Some(name), Vec::new(), None, None);
    }

    /// The text with a space between a known table and a part that is not
    /// known: `"FROM books" + where`.
    #[must_use]
    pub fn with_ends(&self, text: &str) -> String {
        let mut parts = text.split(HOLE);
        let mut found = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            let start = found.rfind(|c: char| !c.is_alphanumeric() && c != '_');
            let word = start.map_or(found.as_str(), |at| {
                found[at..].trim_start_matches(|c: char| !c.is_alphanumeric() && c != '_')
            });
            if self.table(word).is_some() {
                found.push(' ');
            }
            found.push(HOLE);
            found.push_str(part);
        }
        found
    }

    pub(super) fn remove(&mut self, name: Option<&str>) -> Option<Own> {
        self.tables.remove(&name?.to_ascii_lowercase())
    }

    pub fn is_empty(&self) -> bool {
        self.tables.is_empty()
    }

    /// The name of a table as `CREATE TABLE` writes it.
    pub fn table(&self, name: &str) -> Option<&str> {
        self.tables
            .get(&name.to_ascii_lowercase())
            .map(|own| own.name.as_str())
    }
}
