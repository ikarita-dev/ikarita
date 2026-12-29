//! The words of the boxes outside an App (33c): what the App does with a
//! service, and what a request can reach in the database.

use std::collections::BTreeMap;

use ikarita_model::{Map, Part, Role, StableName};

use super::ends::find;
use super::texts::count;

/// The target of a library that sends e-mails to a server of the settings
/// (21b).
const MAIL_SERVER: &str = "e-mail server";

/// The databases whose tables are the ones of the SQL texts.
const SQL: [&str; 11] = [
    "BigQuery",
    "ClickHouse",
    "D1",
    "DuckDB",
    "MySQL",
    "Oracle",
    "PostgreSQL",
    "SQL Server",
    "SQLite",
    "Snowflake",
    "libSQL",
];

pub(super) fn sends_mail(word: &str) -> bool {
    word == MAIL_SERVER || word == "email service"
}

/// What the App does with a service, by the kind of the service.
pub(crate) fn service_word(word: &str) -> Option<&'static str> {
    let kinds = [
        ("payment", "takes payments"),
        ("sign-in", "signs in"),
        ("SMS", "sends messages"),
        ("storage", "keeps files"),
        ("AI", "asks"),
    ];
    if sends_mail(word) {
        return Some("sends e-mails");
    }
    let found = kinds
        .iter()
        .find(|(kind, _)| word.split(' ').any(|own| own == *kind));
    found.map_or(Some("calls"), |(_, does)| Some(*does))
}

pub(crate) fn is_sql(part: &Part) -> bool {
    let engine = part.word.strip_suffix(" database");
    part.role == Role::Data && engine.is_some_and(|engine| SQL.contains(&engine))
}

/// The one SQL database of these parts. With two, the text of the SQL does
/// not say which one has a table.
pub(super) fn sql_store<'n>(
    map: &Map,
    names: impl Iterator<Item = &'n StableName>,
) -> Option<StableName> {
    let found = names.filter_map(|name| find(map, name));
    let mut found = found.filter(|part| is_sql(part));
    let first = found.next()?;
    found.next().is_none().then(|| first.name.clone())
}

/// The tables that a request can reach, of all the ones that the code makes:
/// a person who opens the database finds all of them.
pub(crate) fn table_words(used: usize, all: usize) -> Option<String> {
    let number = count(all.max(used), "table", "tables");
    match used {
        0 => None,
        _ if used < all => Some(format!("{used} of {number}")),
        _ => Some(number),
    }
}

/// The words on the boxes of these parts, in place of their facts: the
/// card has the facts.
pub(crate) fn notes(
    map: &Map,
    names: &[StableName],
    tables: Option<String>,
) -> BTreeMap<StableName, String> {
    let mut notes = BTreeMap::new();
    if let Some(words) = tables
        && let Some(store) = sql_store(map, names.iter())
    {
        notes.insert(store, words);
    }
    notes.extend(mail_notes(names.iter().filter_map(|name| find(map, name))));
    notes
}

/// A mail server has only the name of its setting.
pub(crate) fn mail_notes<'n>(
    parts: impl Iterator<Item = &'n Part>,
) -> impl Iterator<Item = (StableName, String)> {
    let parts = parts.filter(|part| part.word == MAIL_SERVER);
    parts.map(|part| (part.name.clone(), "host in the settings".to_owned()))
}

#[cfg(test)]
mod tests {
    use super::{notes, service_word, table_words};
    use crate::tests::maps::MapMaker;
    use crate::tests::name;
    use ikarita_model::{Map, Role};

    fn map(stores: &[(&str, &str)]) -> Map {
        let mut maker = MapMaker::new();
        for (part, word) in stores {
            maker = maker.tops(&[part]).with(part, |own| {
                own.word = (*word).to_owned();
                own.role = if part.starts_with("queue:") {
                    Role::Outside
                } else {
                    Role::Data
                };
            });
        }
        maker.build()
    }

    #[test]
    fn the_only_sql_database_has_the_number_of_the_tables() {
        let postgres = ("d1:postgresql", "PostgreSQL database");
        let sqlite = ("d1:sqlite", "SQLite database");
        let redis = ("kv:redis", "Redis database");
        let words = |stores: &[(&str, &str)], tables| -> Vec<String> {
            let names: Vec<_> = stores.iter().map(|(part, _)| name(part)).collect();
            notes(&map(stores), &names, table_words(tables, tables))
                .into_values()
                .collect()
        };
        assert_eq!(words(&[postgres, redis], 49), ["49 tables"]);
        assert_eq!(words(&[postgres], 1), ["1 table"]);
        assert_eq!(table_words(36, 37).as_deref(), Some("36 of 37 tables"));
        assert_eq!(table_words(0, 37), None);
        assert!(words(&[postgres], 0).is_empty());
        // The text of the SQL does not say which database has the table.
        assert!(words(&[postgres, sqlite], 3).is_empty());
        let mail = ("queue:smtp", "e-mail server");
        assert_eq!(words(&[mail], 0), ["host in the settings"]);
    }

    #[test]
    fn a_word_says_only_what_the_kind_of_the_service_says() {
        for (kind, word) in [
            ("e-mail server", "sends e-mails"),
            ("email service", "sends e-mails"),
            ("sign-in service", "signs in"),
            ("payment service", "takes payments"),
            ("cloud service", "calls"),
            ("web address", "calls"),
        ] {
            assert_eq!(service_word(kind), Some(word), "{kind}");
        }
    }
}
