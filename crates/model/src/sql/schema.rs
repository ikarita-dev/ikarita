//! The tables that a repository makes: its `.sql` files, and the texts with
//! `CREATE TABLE`.

use std::collections::BTreeMap;

use super::words::words;
use super::{name, skip, starts};
use crate::HOLE;
use crate::repo_path::folders_below;

/// The tables of a repository: each name in small letters, with the name
/// as the code writes it.
#[derive(Debug, Default)]
pub struct Schema {
    tables: BTreeMap<String, String>,
}

/// The folders whose SQL is not the one of the app.
const NOT_SCHEMA: [&str; 6] = ["tests", "test", "fixtures", "examples", "target", "vendor"];

/// True for an `.sql` file that can make the tables of the app: no file of
/// a test, and no file that undoes a migration.
#[must_use]
pub fn is_schema_file(path: &str) -> bool {
    path.ends_with(".sql")
        && !path.ends_with(".down.sql")
        && !path.ends_with("/down.sql")
        && !folders_below(".", path)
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

impl Schema {
    /// Reads the tables that a text makes, removes and renames.
    pub fn read(&mut self, text: &str) {
        let words = words(text);
        let mut at = 0;
        while at < words.len() {
            let rest = &words[at..];
            at += 1;
            let start = if starts(rest, &["create"]) {
                1
            } else if starts(rest, &["drop", "table"]) {
                self.remove(name(rest, skip(rest, 2, &["if", "exists"])));
                continue;
            } else if starts(rest, &["alter", "table"]) {
                let own = skip(rest, 2, &["if", "exists", "only"]);
                let to = rest.get(own + 1..).unwrap_or_default();
                if starts(to, &["rename", "to"]) {
                    self.remove(name(rest, own));
                    self.add(name(to, 2));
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
            if starts(rest.get(kind..).unwrap_or_default(), &["table"]) {
                self.add(name(rest, skip(rest, kind + 1, &["if", "not", "exists"])));
            }
        }
    }

    fn add(&mut self, name: Option<&str>) {
        if let Some(name) = name {
            self.tables
                .insert(name.to_ascii_lowercase(), name.to_owned());
        }
    }

    /// Adds a table that the code makes with no SQL text.
    pub fn insert(&mut self, name: &str) {
        self.add(Some(name));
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

    fn remove(&mut self, name: Option<&str>) {
        if let Some(name) = name {
            self.tables.remove(&name.to_ascii_lowercase());
        }
    }

    pub fn is_empty(&self) -> bool {
        self.tables.is_empty()
    }

    /// The name of a table as `CREATE TABLE` writes it.
    pub fn table(&self, name: &str) -> Option<&str> {
        self.tables
            .get(&name.to_ascii_lowercase())
            .map(String::as_str)
    }
}
