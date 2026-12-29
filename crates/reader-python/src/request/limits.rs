//! What the path of a request in a Python app leaves out (33k): the words for
//! each App, so that a table that the map cannot name is never silent.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{NotFollowed, StableName, WayLimits};

use super::code::Code;
use super::outline::Bind;

/// The names of a library that say that the code has tables of it: a session
/// or a query text of the same library says nothing about them.
const TABLES: [(&str, &[&str]); 5] = [
    (
        "SQLAlchemy",
        &[
            "sqlalchemy.Table",
            "sqlalchemy.ext.declarative.declarative_base",
            "sqlalchemy.orm.DeclarativeBase",
            "sqlalchemy.orm.DeclarativeBaseNoMeta",
            "sqlalchemy.orm.declarative_base",
            "sqlalchemy.orm.registry",
            "sqlalchemy.schema.Table",
        ],
    ),
    ("SQLModel", &["sqlmodel.SQLModel"]),
    ("Django models", &["django.db.models"]),
    ("Peewee", &["peewee", "peewee.Model"]),
    ("Tortoise ORM", &["tortoise.models.Model"]),
];

/// The library whose queries are in files of their own.
const AIOSQL: &str = "aiosql";

/// What each App leaves out; the first ones hide the most.
const LIMITS: [&str; 8] = [
    "the tables and the queries of a library, as SQLAlchemy: the map reads the text of SQL",
    "the middleware of the app",
    "a method, when the code does not say the type of its object",
    "a dependency that the app makes only when it runs",
    "jobs that this code puts in a queue, and events",
    "a table that no CREATE TABLE of the repository makes",
    "rows that the database changes: a trigger, a view, ON DELETE",
    "a service that a library or a setting names: its card names the files",
];

const NOT_FOLLOWED: &str = "This list can miss an address. The map does not follow a call through the middleware of an app, a method of an object whose type the code does not say, or a function that a library calls.";

/// The libraries of each App whose tables or queries the map cannot name.
fn libraries(
    code: &Code<'_>,
    app_of: &dyn Fn(&str) -> Option<StableName>,
) -> BTreeMap<StableName, BTreeSet<&'static str>> {
    let mut found: BTreeMap<StableName, BTreeSet<&str>> = BTreeMap::new();
    for (path, outline) in code.paths.iter().zip(&code.outlines) {
        let binds = outline.functions.iter().flat_map(|own| &own.binds);
        let names = binds.filter_map(|(_, bind)| match bind {
            Bind::Import(full) => Some(full.as_str()),
            _ => None,
        });
        let used: BTreeSet<&str> = names
            .flat_map(|full| {
                let own = TABLES.iter().filter(move |own| own.1.contains(&full));
                own.map(|own| own.0)
                    .chain((full == AIOSQL).then_some(AIOSQL))
            })
            .collect();
        if !used.is_empty()
            && let Some(app) = app_of(path)
        {
            found.entry(app).or_default().extend(used);
        }
    }
    found
}

/// The words of one App: `the tables of SQLAlchemy and SQLModel are not read yet`.
fn unread(used: &BTreeSet<&str>) -> Vec<String> {
    let tables: Vec<&str> = used.iter().copied().filter(|own| *own != AIOSQL).collect();
    let tables = match tables.split_last() {
        None => None,
        Some((last, [])) => Some((*last).to_owned()),
        Some((last, rest)) => Some(format!("{} and {last}", rest.join(", "))),
    };
    let tables = tables.map(|own| format!("the tables of {own} are not read yet"));
    let queries = used.contains(AIOSQL);
    let queries = queries.then(|| format!("the queries of {AIOSQL} are not read"));
    tables.into_iter().chain(queries).collect()
}

/// The words for each App with an address, and for its card.
pub(super) fn limits(
    code: &Code<'_>,
    apps: &BTreeSet<StableName>,
    app_of: &dyn Fn(&str) -> Option<StableName>,
) -> (Vec<NotFollowed>, WayLimits) {
    let used = libraries(code, app_of);
    let of = |app: &StableName| used.get(app).cloned().unwrap_or_default();
    let words = apps.iter().map(|app| {
        let unread = unread(&of(app));
        let more = unread.iter().map(|own| format!(" In this app, {own}."));
        NotFollowed {
            app: app.clone(),
            ending: ".py".to_owned(),
            text: [NOT_FOLLOWED.to_owned()].into_iter().chain(more).collect(),
            gaps: Vec::new(),
            unread,
        }
    });
    // The card of an address names a library only when each App has it: the
    // words are the same for all the Apps of the repository.
    let shared = apps.iter().map(of).reduce(|all, own| &all & &own);
    let limits = WayLimits {
        left_out: LIMITS.into_iter().map(str::to_owned).collect(),
        builders: shared
            .unwrap_or_default()
            .into_iter()
            .map(str::to_owned)
            .collect(),
        start: None,
        nearest: true,
    };
    (words.collect(), limits)
}
