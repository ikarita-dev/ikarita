//! The columns and the foreign keys of a table that a class makes, as the text
//! of `CREATE TABLE`: the schema reads them like the ones of an SQL file.

use super::super::code::{Code, Id, Value};
use super::super::outline::{Bind, Call, Ex};
use super::{Table, around, end, library};

/// One column.
struct Column {
    name: String,
    kind: String,
    is_first: bool,
    /// `users.id`.
    to: Option<(String, String)>,
}

/// The names that a database reads as its own words.
const WORDS: [&str; 16] = [
    "all", "case", "check", "default", "desc", "end", "from", "group", "index", "key", "limit",
    "order", "primary", "select", "table", "user",
];

pub(in crate::request) fn written(name: &str) -> String {
    let is_plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
    if name.chars().all(is_plain) && !WORDS.contains(&name) {
        name.to_owned()
    } else {
        format!("\"{}\"", name.replace('"', ""))
    }
}

/// `users.id`, also with a schema before it.
fn target(text: &str) -> Option<(String, String)> {
    let mut names = text.rsplit('.');
    let column = names.next()?;
    Some((names.next()?.to_owned(), column.to_owned()))
}

/// The call that makes a column, also in `deferred(…)` and in a function of the
/// app that gives one.
fn column_call<'r>(code: &Code<'r>, ex: &'r Ex, scope: Id, depth: usize) -> Option<&'r Call> {
    let Ex::Call(call) = ex else {
        return None;
    };
    match call.callee.last() {
        "Column" | "mapped_column" => return Some(call),
        "Field" if library(code, &call.callee, scope, 0).is_some() => return Some(call),
        "deferred" => return column_call(code, call.args.first()?, scope, depth),
        _ => {}
    }
    let Some(Value::Function(id)) = code.value(&call.callee, scope, 0).filter(|_| depth < 3) else {
        return None;
    };
    let mut gives = code.function(id).gives.iter();
    gives.find_map(|ex| column_call(code, ex, id, depth + 1))
}

/// The first name of a type: `Optional[datetime]`, `uuid.UUID | None`.
fn type_name(ex: &Ex) -> String {
    match ex {
        Ex::Name(name) | Ex::Field(_, name) => name.clone(),
        Ex::Text(text, _) => {
            let mut names = text.split(|c: char| !c.is_alphanumeric() && c != '_');
            let own = names.find(|own| !own.is_empty() && !["Mapped", "Optional"].contains(own));
            own.unwrap_or_default().to_owned()
        }
        Ex::Index(on, args) => match (on.last(), args.first()) {
            ("Mapped" | "Optional" | "Annotated", Some(first)) => type_name(first),
            _ => on.last().to_owned(),
        },
        Ex::Either(all) => all.first().map(type_name).unwrap_or_default(),
        Ex::Call(call) => call.callee.last().to_owned(),
        _ => String::new(),
    }
}

fn key(call: &Call) -> Option<(String, String)> {
    let text = |ex: Option<&Ex>| match ex {
        Some(Ex::Text(text, _)) => target(text),
        _ => None,
    };
    let is_key = |own: &&Ex| matches!(own, Ex::Call(own) if own.callee.last() == "ForeignKey");
    let own = call.args.iter().find(is_key).and_then(|own| match own {
        Ex::Call(own) => match own.args.first()? {
            // `ForeignKey(User.id)`.
            Ex::Field(..) => None,
            first => text(Some(first)),
        },
        _ => None,
    });
    own.or_else(|| text(call.of("foreign_key")))
}

/// A column from its call; `name` is the one of the field.
fn column(name: &str, call: &Call, of: Option<&Ex>) -> Column {
    let mut args = call.args.iter();
    let mut first = args.next();
    let mut name = name.to_owned();
    if let Some(Ex::Text(own, _)) = first {
        name.clone_from(own);
        first = args.next();
    }
    let kind = match first {
        Some(Ex::Call(own)) if own.callee.last() == "ForeignKey" => None,
        own => own.filter(|own| !matches!(own, Ex::Hole)),
    };
    let kind = kind.or_else(|| call.of("sa_type")).or(of);
    Column {
        name,
        kind: kind.map(type_name).unwrap_or_default(),
        is_first: call.of("primary_key").is_some(),
        to: key(call),
    }
}

fn columns<'r>(code: &Code<'r>, table: &Table<'r>) -> Vec<Column> {
    let mut found: Vec<Column> = Vec::new();
    if let Some(own) = table.call {
        for ex in own.args.iter().skip(1) {
            if let Ex::Call(call) = ex
                && call.callee.last() == "Column"
            {
                found.push(column("", call, None));
            }
        }
        return found;
    }
    let is_sqlmodel = table.class.is_some_and(|own| code.class(own).is_table)
        && !table.fields.iter().any(|own| own.0 == "__tablename__")
        || table.fields.iter().any(|(_, bind, class)| {
            matches!(bind, Bind::Value(Some(Ex::Call(call)), _) if call.callee.last() == "Field"
                && library(code, &call.callee, around(code, *class), 0).is_some())
        });
    for (name, bind, class) in &table.fields {
        let Bind::Value(value, of) = bind else {
            continue;
        };
        if name.starts_with("__") || *name == "model_config" {
            continue;
        }
        let scope = around(code, *class);
        let call = value
            .as_ref()
            .and_then(|ex| column_call(code, ex, scope, 0));
        let own = match (call, of) {
            (Some(call), of) => column(name, call, of.as_ref()),
            (None, Some(of)) => {
                let is_relation = matches!(value, Some(Ex::Call(call))
                    if ["relationship", "Relationship"].contains(&call.callee.last()));
                let is_mapped = matches!(of, Ex::Index(on, _) if on.last() == "Mapped");
                let is_no_column = matches!(of, Ex::Index(on, _) if on.last() == "ClassVar");
                if is_relation || is_no_column || !(is_sqlmodel || is_mapped) {
                    continue;
                }
                column(name, &Call::default(), Some(of))
            }
            _ => continue,
        };
        // A class can write a column of its base again.
        found.retain(|before| before.name != own.name);
        found.push(own);
    }
    found
}

/// `ForeignKeyConstraint(["user_id"], ["users.id"])` in `__table_args__`.
fn rules(table: &Table<'_>) -> Vec<(Vec<String>, String, Vec<String>)> {
    let args = table.fields.iter().filter(|own| own.0 == "__table_args__");
    let args = args.filter_map(|own| match own.1 {
        Bind::Value(Some(ex), _) => Some(ex),
        _ => None,
    });
    let mut front: Vec<&Ex> = args.collect();
    front.extend(table.call.iter().flat_map(|own| &own.args));
    let texts = |ex: Option<&Ex>| -> Vec<String> {
        let all = ex.map_or_else(Vec::new, Ex::inner).into_iter();
        all.filter_map(|own| match own {
            Ex::Text(text, _) => Some(text.clone()),
            _ => None,
        })
        .collect()
    };
    let mut found = Vec::new();
    while let Some(ex) = front.pop() {
        match ex {
            Ex::List(all) => front.extend(all),
            Ex::Call(call) if call.callee.last() == "ForeignKeyConstraint" => {
                let own = texts(call.at(0, "columns"));
                let to: Vec<_> = texts(call.at(1, "refcolumns"))
                    .iter()
                    .filter_map(|own| target(own))
                    .collect();
                if let Some((table, _)) = to.first().filter(|_| own.len() == to.len()) {
                    found.push((
                        own,
                        table.clone(),
                        to.iter().map(|own| own.1.clone()).collect(),
                    ));
                }
            }
            _ => {}
        }
    }
    found
}

/// The tables that the foreign keys name.
pub(super) fn keys<'r>(code: &Code<'r>, table: &Table<'r>) -> Vec<String> {
    let own = columns(code, table).into_iter();
    let own = own.filter_map(|own| own.to).map(|own| own.0);
    own.chain(rules(table).into_iter().map(|own| own.1))
        .collect()
}

/// The table as SQL: `CREATE TABLE users (id Uuid PRIMARY KEY, …);`.
pub(in crate::request) fn sql<'r>(code: &Code<'r>, table: &Table<'r>) -> String {
    let list = |all: &[String]| {
        let all: Vec<String> = all.iter().map(|own| written(own)).collect();
        all.join(", ")
    };
    let mut parts: Vec<String> = columns(code, table)
        .into_iter()
        .map(|own| {
            let first = if own.is_first { " PRIMARY KEY" } else { "" };
            let to = own.to.map(|(table, column)| {
                format!(" REFERENCES {}({})", written(&table), written(&column))
            });
            format!(
                "{} {}{first}{}",
                written(&own.name),
                own.kind,
                to.unwrap_or_default()
            )
        })
        .collect();
    parts.extend(rules(table).into_iter().map(|(own, to, columns)| {
        let (own, columns) = (list(&own), list(&columns));
        format!("FOREIGN KEY ({own}) REFERENCES {}({columns})", written(&to))
    }));
    format!(
        "CREATE TABLE {} ({});",
        written(&table.name),
        parts.join(", ")
    )
}

/// True when a class of a library makes the relation of a field.
pub(super) fn is_relation<'r>(code: &Code<'r>, call: &'r Call, scope: Id) -> bool {
    library(code, &call.callee, scope, 0)
        .is_some_and(|own| ["relationship", "Relationship"].contains(&end(&own)))
}
