//! What the path of a request in a Python app leaves out (33k): the words for
//! each App, so that a table that the map cannot name is never silent.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use ikarita_model::{NotFollowed, Place, StableName, Stop, WayLimits};

use super::RequestFacts;
use super::code::{Code, Id, Type, Value};
use super::orm::{Table, Tables};
use super::outline::{Bind, Ex};

/// The names of a library that say that the code has tables of it: a session
/// or a query text of the same library says nothing about them.
const TABLES: [(&str, &[&str]); 2] = [
    ("Peewee", &["peewee", "peewee.Model"]),
    ("Tortoise ORM", &["tortoise.models.Model"]),
];

/// The library whose queries are in files of their own.
const AIOSQL: &str = "aiosql";

/// What each App leaves out; the first ones hide the most.
const LIMITS: [&str; 7] = [
    "the middleware of the app",
    "a method, when the code does not say the type of its object",
    "a dependency that the app makes only when it runs",
    "jobs that this code puts in a queue, and events",
    NOT_MADE,
    "rows that the database changes: a trigger, a view, ON DELETE",
    "a service that a library or a setting names: its card names the files",
];

/// The same for an App of Django: the code that runs before each view is not
/// the only part that a person can miss (33m).
const DJANGO: [&str; 9] = [
    "the code before each address: the session, the sign-in, the middleware",
    "queries that the page itself starts",
    "tables that a package uses by itself, for example the sessions of Django",
    "a method, when the code does not say the type of its object",
    "a function that hears each saved row and chooses by itself",
    "lines that wait for a value which only some callers give",
    "jobs that this code puts in a queue, and events",
    "rows that the database changes: a trigger, a view, ON DELETE",
    "a service that a library or a setting names: its card names the files",
];

const NOT_MADE: &str = "a table that no CREATE TABLE of the repository makes";
const NOT_MADE_BY_CLASS: &str = "a table that no class and no CREATE TABLE of the repository makes";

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

/// `Django models, Peewee and aiosql`.
fn names(used: &BTreeSet<&str>) -> Option<String> {
    let last = used.last()?;
    let rest: Vec<&str> = used.iter().copied().filter(|own| own != last).collect();
    Some(match rest.is_empty() {
        true => (*last).to_owned(),
        false => format!("{} and {last}", rest.join(", ")),
    })
}

/// The words of one App: `the tables of Django models are not read yet`.
fn unread(used: &BTreeSet<&str>) -> Vec<String> {
    let tables: BTreeSet<&str> = used.iter().copied().filter(|own| *own != AIOSQL).collect();
    let tables = names(&tables).map(|own| format!("the tables of {own} are not read yet"));
    let queries = used.contains(AIOSQL);
    let queries = queries.then(|| format!("the queries of {AIOSQL} are not read"));
    tables.into_iter().chain(queries).collect()
}

/// The Apps whose requests reach no table, with the number of the tables that
/// the classes of SQLAlchemy make for them: the map does not see the way, and a
/// person must not read it as "nobody uses them".
pub(super) fn unreached(
    code: &Code<'_>,
    orm: &Tables<'_>,
    facts: &RequestFacts,
    apps: &BTreeSet<StableName>,
    app_of: &dyn Fn(&str) -> Option<StableName>,
) -> BTreeMap<StableName, usize> {
    let mut next: HashMap<&Stop, Vec<&Stop>> = HashMap::new();
    for step in &facts.steps {
        next.entry(&step.from).or_default().push(&step.to);
    }
    let with_tables: HashSet<&Stop> = facts.tables.iter().map(|own| &own.from).collect();
    let mut found = BTreeMap::new();
    for app in apps {
        let is_own = |own: &&Table<'_>| {
            apps.len() == 1 || app_of(code.paths[own.file]).as_ref() == Some(app)
        };
        let tables: BTreeSet<&str> = orm
            .all
            .iter()
            .filter(is_own)
            .map(|own| own.name.as_str())
            .collect();
        if tables.is_empty() {
            continue;
        }
        let starts = facts.starts.iter();
        let starts = starts.filter(|own| app_of(&own.way_in).as_ref() == Some(app));
        let mut front: Vec<&Stop> = starts.filter_map(|own| own.to.as_ref()).collect();
        let mut seen: HashSet<&Stop> = HashSet::new();
        let mut is_reached = false;
        while let Some(stop) = front.pop().filter(|_| !is_reached) {
            if seen.insert(stop) {
                is_reached = with_tables.contains(stop);
                front.extend(next.get(stop).into_iter().flatten());
            }
        }
        if !is_reached {
            found.insert(app.clone(), tables.len());
        }
    }
    found
}

/// The first parameter of a followed function that is a `Protocol`: the code
/// does not say there which class it gets.
pub(super) fn protocol(code: &Code<'_>, seen: &HashSet<Id>) -> Option<Place> {
    let mut seen: Vec<Id> = seen.iter().copied().collect();
    seen.sort_by_key(|id| (code.paths[id.file], code.function(*id).line));
    let is_protocol = |class: Id| {
        let own = code.class(class);
        let scope = Id {
            file: class.file,
            at: own.around,
        };
        let mut bases = own.bases.iter().map(|base| match base {
            Ex::Index(on, _) => on,
            base => base,
        });
        bases.any(|base| {
            matches!(code.value(base, scope, 0), Some(Value::Lib(full))
                if full.starts_with("typing") && full.ends_with(".Protocol"))
        })
    };
    seen.into_iter().find_map(|id| {
        let own = code.function(id);
        let mut types = own.parameters.iter().filter_map(|own| own.of.as_ref());
        let has = types.any(
            |of| matches!(code.type_of(of, id, 0), Some(Type::Class(class)) if is_protocol(class)),
        );
        has.then(|| Place::line(code.paths[id.file], own.line))
    })
}

/// The words for each App with an address, and for its card.
pub(super) fn limits(
    code: &Code<'_>,
    orm: &Tables<'_>,
    unreached: &BTreeMap<StableName, usize>,
    apps: &BTreeSet<StableName>,
    app_of: &dyn Fn(&str) -> Option<StableName>,
    is_django: bool,
) -> (Vec<NotFollowed>, WayLimits) {
    let used = libraries(code, app_of);
    let of = |app: &StableName| used.get(app).cloned().unwrap_or_default();
    let words = apps.iter().map(|app| {
        let mut unread = unread(&of(app));
        unread.extend(unreached.get(app).map(|tables| {
            let word = if *tables == 1 { "table" } else { "tables" };
            format!("the map cannot follow them to the {tables} {word}")
        }));
        NotFollowed {
            app: app.clone(),
            ending: ".py".to_owned(),
            text: NOT_FOLLOWED.to_owned(),
            gaps: Vec::new(),
            unread,
        }
    });
    // The card of an address names a library only when each App has it: the
    // words are the same for all the Apps of the repository.
    let shared = apps.iter().map(of).reduce(|all, own| &all & &own);
    let shared = shared.unwrap_or_default();
    let all: BTreeSet<&str> = apps.iter().flat_map(of).collect();
    let some = if all == shared {
        ""
    } else {
        ", in the apps that use it"
    };
    let queries = names(&all).map(|own| {
        format!("the tables and the queries of {own}{some}: the map reads only the text of SQL")
    });
    let mut builders: Vec<String> = shared.into_iter().map(str::to_owned).collect();
    // No name: the card says only that an address with no table can use some.
    if builders.is_empty() && !apps.is_empty() && apps.iter().all(|own| unreached.contains_key(own))
    {
        builders.push(String::new());
    }
    let own: Vec<String> = match is_django {
        true => DJANGO.map(str::to_owned).to_vec(),
        false => LIMITS
            .map(|own| match own {
                NOT_MADE if !orm.is_empty() => NOT_MADE_BY_CLASS.to_owned(),
                own => own.to_owned(),
            })
            .to_vec(),
    };
    let limits = WayLimits {
        left_out: queries.into_iter().chain(own).collect(),
        builders,
        start: None,
        nearest: true,
    };
    (words.collect(), limits)
}
