//! The tables that a query names and that no `CREATE TABLE` of the repository
//! makes (39d). A wrong name is worse than none: a name that this code is not
//! sure of gives nothing.

use std::collections::{BTreeMap, BTreeSet};

use super::words::{Word, placed};
use super::{name, tables};
use crate::repo_path::folders_below;
use crate::{HOLE, NotLookedFor, Place};

/// The words before a `(` in which `FROM` names no table: `extract(epoch FROM
/// made_at)`.
const STARTS: [&str; 5] = ["select", "with", "insert", "update", "delete"];

/// The names that a database or a statement gives by itself.
const GIVEN: [&str; 8] = [
    "dual", "excluded", "new", "old", "inserted", "deleted", "current", "set",
];

/// The starts of the names of the tables of a database.
const OF_DATABASE: [&str; 5] = ["pg_", "sqlite_", "sys_", "information_schema", "mysql"];

/// The tables in which a tool writes down the migrations that it ran.
const OF_MIGRATIONS: [&str; 9] = [
    "_sqlx_migrations",
    "__diesel_schema_migrations",
    "refinery_schema_history",
    "seaql_migrations",
    "schema_migrations",
    "goose_db_version",
    "gorp_migrations",
    "flyway_schema_history",
    "atlas_schema_revisions",
];

/// The signs and the words that a query has, and a sentence in English does
/// not: `Select a file from the list`.
const OF_QUERY: [&str; 6] = ["where", "values", "set", "join", "limit", "returning"];

/// The tables that a complete query names, each name in small letters. A
/// text with a part that only the running program knows gives none.
#[must_use]
pub fn sure_tables(text: &str) -> BTreeSet<String> {
    let found = tables(text);
    if !found.complete || found.open || text.contains(HOLE) {
        return BTreeSet::new();
    }
    let (words, places) = placed(text);
    if !is_query(text, &words) {
        return BTreeSet::new();
    }
    let sure = found.named.iter().map(|own| own.table.as_str());
    sure.filter(|table| {
        let is_own = |at: usize| is_of_the_app(&text[places[at].clone()]);
        is_plain(table) && is_a_table_everywhere(table, &words, &is_own)
    })
    .map(str::to_ascii_lowercase)
    .collect()
}

/// The words of a sentence that a query does not have outside its quotes and
/// its comments: `update an app from its sources (and build it)`.
const OF_SENTENCE: [&str; 9] = [
    "the", "an", "its", "their", "your", "this", "which", "are", "them",
];

/// True for a text that is a query and no sentence.
fn is_query(text: &str, words: &[Word]) -> bool {
    let has = |own: &str| words.iter().any(|word| word.is(own));
    // The word that each statement of the kind has.
    let is_whole = [("update", "set"), ("insert", "into"), ("delete", "from")]
        .iter()
        .all(|(start, own)| !words[0].is(start) || has(own));
    if !is_whole || OF_SENTENCE.iter().any(|own| has(own)) {
        return false;
    }
    let is_written = text
        .split_whitespace()
        .next()
        .is_some_and(|first| first.len() > 1 && !first.contains(|c: char| c.is_lowercase()));
    let is_sign = |word: &Word| matches!(word, Word::Value | Word::Sign('*' | '=' | '('));
    is_written || words.iter().any(is_sign) || OF_QUERY.iter().any(|own| has(own))
}

/// True for a name that can be a table of the app.
fn is_plain(table: &str) -> bool {
    let small = table.to_ascii_lowercase();
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    // A `_` at an end is a sign of Markdown.
    small.starts_with(|c: char| c.is_ascii_alphabetic())
        && !small.ends_with('_')
        // PostgreSQL makes it for a `SERIAL` column.
        && !small.ends_with("_seq")
        && small.chars().all(is_name)
        && !GIVEN.contains(&small.as_str())
        && !OF_MIGRATIONS.contains(&small.as_str())
        && !OF_DATABASE.iter().any(|own| small.starts_with(own))
}

/// True for a name with no schema, or with the one that a database has from
/// the start: `information_schema.tables` is not a table of the app.
fn is_of_the_app(written: &str) -> bool {
    let is_quote = |c: char| matches!(c, '"' | '`' | '[' | ']') || c.is_whitespace();
    written.rsplit_once('.').is_none_or(|(schema, _)| {
        let schema = schema.trim_matches(is_quote).to_ascii_lowercase();
        ["public", "main", "dbo"].contains(&schema.as_str())
    })
}

/// The words before the name of a table.
const BEFORE_TABLE: [&str; 9] = [
    "from", "join", "into", "update", "using", "only", "lateral", "truncate", "table",
];

/// True when each place with this name is the place of a table. One place
/// that can be a function, a column, a short name or a value is enough to say
/// nothing: `FROM shops, generate_series(1, 9)`, `UPDATE v SET … FROM visits v`.
fn is_a_table_everywhere(table: &str, words: &[Word], is_own: &dyn Fn(usize) -> bool) -> bool {
    (0..words.len()).all(|at| {
        if !name(words, at).is_some_and(|own| own.eq_ignore_ascii_case(table)) {
            return true;
        }
        if !is_own(at) {
            return false;
        }
        let Some(before) = at.checked_sub(1).map(|at| &words[at]) else {
            return false;
        };
        let is_open = matches!(words.get(at + 1), Some(Word::Sign('(')));
        if before.is("into") {
            // `SELECT … INTO recent` makes the table.
            let first = at.checked_sub(2).map(|at| &words[at]);
            return first.is_some_and(|own| {
                ["insert", "replace", "merge", "ignore"]
                    .iter()
                    .any(|start| own.is(start))
            });
        }
        let is_place = *before == Word::Sign(',') || BEFORE_TABLE.iter().any(|own| before.is(own));
        is_place && !is_open && is_in_query(words, at)
    })
}

/// True when the nearest open bracket before the place, when there is one,
/// starts a query.
fn is_in_query(words: &[Word], at: usize) -> bool {
    let mut closed = 0;
    for own in (0..at).rev() {
        match words[own] {
            Word::Sign(')') => closed += 1,
            Word::Sign('(') if closed > 0 => closed -= 1,
            Word::Sign('(') => {
                let first = words.get(own + 1);
                return first.is_some_and(|first| STARTS.iter().any(|own| first.is(own)));
            }
            _ => {}
        }
    }
    true
}

/// The endings of the code that can make tables with no SQL text.
const CODE: [&str; 11] = [
    "rs", "go", "py", "rb", "php", "ts", "js", "java", "kt", "xml", "yaml",
];

/// True for a file that can make tables in another way than SQL: a schema of
/// Prisma or Rails, a migration in code, or an app of another language. `own`
/// is the manifest of the reader.
fn makes_tables_elsewhere(path: &str, own: &str) -> bool {
    let file = path.rsplit('/').next().unwrap_or(path);
    let is_manifest = [
        "Cargo.toml",
        "go.mod",
        "composer.json",
        "Gemfile",
        "manage.py",
        "alembic.ini",
    ]
    .contains(&file);
    (is_manifest && file != own)
        || ending(path) == "prisma"
        // A packed dump or a template.
        || (file.contains(".sql.") && !["sql", "go", "rs"].contains(&ending(path)))
        || file == "schema.rb"
        || (CODE.contains(&ending(path))
            && folders_below(".", path).iter().any(|name| {
                name.starts_with("migrat") || ["drizzle", "alembic", "ent"].contains(name)
            }))
}

fn is_sql(path: &str) -> bool {
    ["sql", "psql", "ddl", "sh"].contains(&ending(path))
}

fn ending(path: &str) -> &str {
    let file = path.rsplit('/').next().unwrap_or(path);
    file.rsplit_once('.').map_or("", |(_, ending)| ending)
}

/// The endings of the files that make no table: texts for people, data and
/// what no reader opens.
const NO_CODE: [&str; 22] = [
    "md", "mdx", "lock", "json", "svg", "css", "scss", "html", "csv", "png", "jpg", "jpeg", "gif",
    "webp", "ico", "pdf", "woff", "woff2", "ttf", "gz", "zip", "wasm",
];

/// The calls that make a table with no SQL text.
const CALLS: [&str; 6] = [
    "Table::create",
    "create_table",
    "createTable",
    "CreateTable",
    "AutoMigrate",
    "create_all",
];

/// What the raw text of a file can make. It takes too many names rather than
/// one less, because the reader does not read each text of the code: a table
/// that an array of texts makes, a view, a function.
#[derive(Debug, Default)]
struct Made {
    names: BTreeSet<String>,
    /// True when something makes a table whose name the text does not say.
    is_open: bool,
}

impl Made {
    fn read(&mut self, text: &str) {
        self.is_open |= CALLS.iter().any(|own| text.contains(own));
        let small = text.to_ascii_lowercase();
        for start in ["create", "rename"] {
            for (at, _) in small.match_indices(start) {
                self.after(start, &small[at + start.len()..]);
            }
        }
    }

    fn after(&mut self, start: &str, rest: &str) {
        let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
        if rest.starts_with(is_word) {
            return;
        }
        let end = rest.char_indices().nth(300).map_or(rest.len(), |own| own.0);
        // The code writes a new line in a text as `\n`.
        let near = rest[..end].replace("\\n", " ").replace("\\t", " ");
        let own = || near.split(|c| !is_word(c)).filter(|own| !own.is_empty());
        // The words that can hold the name: `a TO b` after `RENAME`.
        let mut names = 0..5;
        if start == "create" {
            const KINDS: [&str; 5] = ["table", "view", "function", "procedure", "sequence"];
            let Some(kind) = own().take(5).position(|own| KINDS.contains(&own)) else {
                return;
            };
            let is_filler = |own: &&str| ["if", "not", "exists"].contains(own);
            let first = kind + 1 + own().skip(kind + 1).take_while(is_filler).count();
            // `shop.visits`: the schema and the name.
            names = first..first + 2;
            self.is_open |= own().nth(kind) == Some("table") && is_open_name(&near);
        }
        let names = own().skip(names.start).take(names.len());
        self.names.extend(names.map(str::to_owned));
    }
}

/// True when only the running program knows the name after `TABLE`:
/// `CREATE TABLE {name}`, `"CREATE TABLE " + name`. A comment that says
/// `CREATE TABLE` makes nothing.
fn is_open_name(near: &str) -> bool {
    let mut after = near.split_once("table").map_or("", |(_, rest)| rest);
    for word in ["if", "not", "exists"] {
        after = after.trim_start().strip_prefix(word).unwrap_or(after);
    }
    let name = after.trim_start();
    if name.len() == after.len() {
        return false;
    }
    let is_quote = |c: char| matches!(c, '"' | '`' | '\'' | '[' | '\\');
    let own = name.trim_start_matches(is_quote);
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.';
    let rest = own.trim_start_matches(is_name);
    rest.starts_with(['{', '%', '$']) || (rest.len() == own.len() && own.len() < name.len())
}

/// The entries of the tables that the queries name and that nothing in the
/// repository makes, each with the place of its first query. It gives none
/// when the tables can come from something else than an SQL text: `own` is the
/// manifest of the reader, and `paths` are all files. It reads them only when
/// there is a table to look for.
pub fn not_made<'p>(
    mut tables: BTreeMap<String, Place>,
    own: &str,
    paths: impl Iterator<Item = &'p str> + Clone,
    read: &dyn Fn(&str) -> Option<String>,
) -> Vec<NotLookedFor> {
    if tables.is_empty() || paths.clone().any(|path| makes_tables_elsewhere(path, own)) {
        return Vec::new();
    }
    for path in paths.filter(|path| !NO_CODE.contains(&ending(path))) {
        let mut made = Made::default();
        match read(path) {
            Some(text) => made.read(&text),
            // Too large, or not in UTF-8: it can make the table.
            None => made.is_open = CODE.contains(&ending(path)) || is_sql(path),
        }
        tables.retain(|table, _| !made.names.contains(table));
        if made.is_open || tables.is_empty() {
            return Vec::new();
        }
    }
    missing_entries(&tables)
}

/// The most tables that get a line of their own.
const NAMED: usize = 10;

/// The end of the text of each entry.
const NOT_MADE: &str = "no CREATE TABLE of the repository makes";

/// The entries of the tables, each one with its first query.
fn missing_entries(tables: &BTreeMap<String, Place>) -> Vec<NotLookedFor> {
    let named = tables
        .iter()
        .take(NAMED)
        .map(|(table, place)| NotLookedFor {
            text: format!("the table {table}, which {NOT_MADE}"),
            place: Some(place.clone()),
        });
    let more = tables.len().saturating_sub(NAMED);
    let words = if more == 1 { "table" } else { "tables" };
    let more = (more > 0).then(|| NotLookedFor {
        text: format!("{more} more {words} that {NOT_MADE}"),
        place: None,
    });
    named.chain(more).collect()
}

#[cfg(test)]
mod tests;
