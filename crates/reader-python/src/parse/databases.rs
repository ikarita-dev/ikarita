use std::cell::LazyCell;

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::names::Names;
use super::{arguments, bare, children, fixed_text, line_of, text};

/// How the code names an engine (32d, D626), the surest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum How {
    /// `ENGINE` of `DATABASES["default"]` of Django.
    Django,
    /// The same inside an `if`, or from a variable with a default.
    DjangoChoice,
    /// The scheme of a fixed address, or a type such as `PostgresDsn`.
    Address,
    /// The scheme of a default address.
    Default,
}

/// One word for an engine. Nothing else of an address leaves the parse.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct EngineWord {
    pub engine: String,
    pub how: How,
    pub line: u32,
}

/// The variant of the catalog of a word for an engine: the last name of a
/// backend of Django, or a scheme. Each other word is nothing.
pub(crate) fn engine_word(word: &str) -> Option<&'static str> {
    let word = word.trim().to_ascii_lowercase();
    let word = word.split('+').next().unwrap_or_default();
    Some(match word {
        "postgres"
        | "postgresql"
        | "postgresql_psycopg2"
        | "postgis"
        | "psycopg"
        | "pgsql"
        | "cockroachdb" => "postgresql",
        "mysql" | "mariadb" | "mysqlclient" => "mysql",
        "sqlite" | "sqlite3" | "spatialite" => "sqlite",
        "oracle" => "oracle",
        "mssql" | "sql_server" => "sql-server",
        _ => return None,
    })
}

/// The engine of the text before `://` of an address. The text can start a
/// string with variables, and stand at the left of a `+`.
pub(super) fn scheme(node: Node<'_>, source: &str) -> Option<&'static str> {
    let mut node = bare(node);
    while node.kind() == "binary_operator" {
        node = bare(node.child_by_field_name("left")?);
    }
    if node.kind() == "concatenated_string" {
        node = *children(node).first()?;
    }
    if node.kind() != "string" {
        return None;
    }
    let mut cursor = node.walk();
    let first = node
        .children(&mut cursor)
        .find(|child| child.kind() != "string_start")?;
    if first.kind() != "string_content" {
        return None;
    }
    engine_word(text(first, source).split_once("://")?.0)
}

/// True for the name of a setting that holds the address of the database.
fn is_address_name(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    ["DATABASE_URL", "DATABASE_URI", "DB_URL", "DB_URI"]
        .iter()
        .any(|end| name.ends_with(end))
}

/// The functions that open a database by its address.
const OPENERS: [&str; 5] = [
    "create_engine",
    "create_async_engine",
    "engine_from_config",
    "SqliteDatabase",
    "connect_db",
];
/// The functions that give the value of a variable or its default.
const READERS: [&str; 8] = [
    "getenv", "get", "config", "db", "db_url", "parse", "url", "Field",
];

/// The engine that a call names by an address.
pub(super) fn of_call(node: Node<'_>, source: &str, names: &Names) -> Option<EngineWord> {
    let function = node.child_by_field_name("function")?;
    let last = match function.kind() {
        "attribute" => text(function.child_by_field_name("attribute")?, source),
        "identifier" => text(function, source),
        _ => return None,
    };
    // Few calls have a name of the lists: only these need their arguments.
    let given = LazyCell::new(|| arguments(node, source));
    let word = |engine: &'static str, how| {
        Some(EngineWord {
            engine: engine.to_owned(),
            how,
            line: line_of(node),
        })
    };
    if OPENERS.contains(&last) {
        return scheme(given.at(0, &["url"])?, source)
            .and_then(|engine| word(engine, How::Address));
    }
    let full = names.full(function, source).unwrap_or_default();
    if full.ends_with("URL.create") {
        let name = fixed_text(given.at(0, &["drivername"])?, source)?;
        return engine_word(&name).and_then(|engine| word(engine, How::Address));
    }
    if READERS.contains(&last) {
        let default = given.of(&["default"]).or(given.plain.get(1).copied())?;
        return scheme(default, source).and_then(|engine| word(engine, How::Default));
    }
    None
}

/// The engine that the value of a name gives: `DATABASES` of Django, or an
/// address. `choice` is true inside an `if`.
pub(super) fn of_value(
    name: &str,
    value: Node<'_>,
    source: &str,
    choice: bool,
) -> Option<EngineWord> {
    let value = bare(value);
    if name == "DATABASES" {
        let (engine, line, choice) = django(value, source, choice)?;
        return Some(EngineWord {
            engine: engine.to_owned(),
            how: if choice {
                How::DjangoChoice
            } else {
                How::Django
            },
            line,
        });
    }
    if !is_address_name(name) {
        return None;
    }
    let (value, how) = match value.kind() {
        // `os.getenv("DATABASE_URL") or "sqlite:///app.db"`
        "boolean_operator" => (value.child_by_field_name("right")?, How::Default),
        _ => (value, if choice { How::Default } else { How::Address }),
    };
    scheme(value, source).map(|engine| EngineWord {
        engine: engine.to_owned(),
        how,
        line: line_of(value),
    })
}

/// The value of a key of a dictionary.
fn entry<'t>(dictionary: Node<'t>, wanted: &str, source: &str) -> Option<Node<'t>> {
    if dictionary.kind() != "dictionary" {
        return None;
    }
    children(dictionary).into_iter().find_map(|pair| {
        let key = fixed_text(pair.child_by_field_name("key")?, source)?;
        (key == wanted)
            .then(|| pair.child_by_field_name("value"))
            .flatten()
    })
}

/// `ENGINE` of the entry `default` of `DATABASES`, and if it is a choice.
fn django(value: Node<'_>, source: &str, choice: bool) -> Option<(&'static str, u32, bool)> {
    let engine = bare(entry(entry(value, "default", source)?, "ENGINE", source)?);
    let word = |text: String| engine_word(text.rsplit('.').next().unwrap_or_default());
    if let Some(text) = fixed_text(engine, source) {
        return Some((word(text)?, line_of(engine), choice));
    }
    // `os.environ.get("DB_ENGINE", "django.db.backends.postgresql")`
    if engine.kind() != "call" {
        return None;
    }
    let default = arguments(engine, source).at(1, &["default"])?;
    Some((word(fixed_text(default, source)?)?, line_of(engine), true))
}

/// The engine of a type of the settings of pydantic.
pub(super) fn of_type(name: &str) -> Option<&'static str> {
    match name {
        "PostgresDsn" => Some("postgresql"),
        "MySQLDsn" | "MariaDBDsn" => Some("mysql"),
        _ => None,
    }
}
