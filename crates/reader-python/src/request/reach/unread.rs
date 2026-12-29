//! The queries whose text the code does not say (33k): `conn.execute(text)`
//! with a text that only the running program knows. The card of the address
//! says how many there are, so that no table is missing in silence.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use ikarita_model::{OpenQuery, Place};

use super::super::code::{Bound, Id, Value};
use super::super::outline::{Bind, Call, Ex};
use super::Reach;
use super::said::Said;

/// The methods whose first value is the text of a query.
const ASKS: [&str; 5] = [
    "execute",
    "executemany",
    "executescript",
    "exec",
    "exec_driver_sql",
];

/// The same, for the libraries that have them.
const FETCHES: [&str; 6] = [
    "fetch",
    "fetchrow",
    "fetchval",
    "fetch_all",
    "fetch_one",
    "fetch_val",
];
const WITH_FETCHES: [&str; 2] = ["asyncpg", "databases"];

/// The libraries that send a query to a database.
const LIBRARIES: [&str; 17] = [
    "aiomysql",
    "aiosqlite",
    "apsw",
    "asyncpg",
    "cx_Oracle",
    "databases",
    "duckdb",
    "mariadb",
    "mysql",
    "MySQLdb",
    "oracledb",
    "psycopg",
    "psycopg2",
    "pymysql",
    "pyodbc",
    "sqlalchemy",
    "sqlite3",
];

/// The libraries that build a query with no text.
pub(super) const BUILD: [&str; 2] = ["sqlalchemy", "sqlmodel"];

/// The words of a name that says a database: other objects have `execute` too.
const NAMES: [&str; 14] = [
    "c",
    "con",
    "conn",
    "connect",
    "connection",
    "cur",
    "cursor",
    "database",
    "db",
    "engine",
    "session",
    "sqlite",
    "transaction",
    "tx",
];

/// A place in a function.
type At = (Id, u32);

/// The queries that the map cannot read, by their place.
#[derive(Default)]
pub(super) struct Unread {
    pub unknown: BTreeSet<At>,
    pub built: BTreeSet<At>,
    /// True when the map does not read the queries that a library builds.
    pub is_built: bool,
}

impl Unread {
    /// Adds a query, except one that the caller says.
    fn add(&mut self, said: &Said, at: At) {
        match said {
            Said::Unknown | Said::Inside => self.unknown.insert(at),
            Said::Built => self.is_built && self.built.insert(at),
            Said::Known | Said::Given(..) => false,
        };
    }
}

/// True when the expression is in the other one.
fn is_in(ex: &Call, all: &Ex) -> bool {
    matches!(all, Ex::Call(own) if **own == *ex)
        || all.inner().into_iter().any(|own| is_in(ex, own))
}

impl<'r> Reach<'_, 'r> {
    /// The queries with no known text in the functions that a request reaches.
    pub(super) fn unread(&self, seen: &HashSet<Id>, open: &BTreeSet<OpenQuery>) -> Unread {
        let mut found = Unread {
            is_built: self.orm.is_empty(),
            ..Unread::default()
        };
        let used = |all: &[&str]| self.imports(all);
        if !used(&LIBRARIES) && !used(&BUILD) {
            return found;
        }
        let fetches = used(&WITH_FETCHES);
        let places: HashSet<&Place> = open.iter().map(|own| &own.place).collect();
        let mut calls: Vec<(Id, &'r Call)> = Vec::new();
        let mut inside: Vec<(Id, &'r Call)> = Vec::new();
        let mut given: BTreeMap<(Id, usize), BTreeSet<At>> = BTreeMap::new();
        for id in seen {
            let mut front: Vec<&'r Ex> = self.code.function(*id).runs.iter().collect();
            while let Some(ex) = front.pop() {
                front.extend(ex.inner());
                let Ex::Call(call) = ex else {
                    continue;
                };
                calls.push((*id, call));
                let Some(text) = self.asked(call, *id, fetches) else {
                    continue;
                };
                match self.said(text, *id, 0) {
                    Said::Inside => inside.push((*id, call)),
                    Said::Given(of, place) => {
                        let at = (*id, call.line);
                        given.entry((of, place)).or_default().insert(at);
                    }
                    // The text itself says that its table is unknown: one
                    // query, also when the call has more than one line.
                    Said::Unknown if self.is_open(call, *id, &places) => {}
                    said => found.add(&said, (*id, call.line)),
                }
            }
        }
        for (id, call) in inside {
            self.in_lambda(&calls, id, call, &mut found);
        }
        if !given.is_empty() {
            self.callers(&calls, given, &mut found);
        }
        // Beside the import of a library that builds queries, the query is one
        // of that library.
        let is_built = |own: &At| self.file_imports(own.0.file, &BUILD);
        let (built, unknown) = found.unknown.into_iter().partition(is_built);
        found.unknown = unknown;
        found.built.append(&mut { built });
        found
    }

    /// True when a text inside the call is one of the open queries.
    fn is_open(&self, call: &'r Call, id: Id, places: &HashSet<&Place>) -> bool {
        let mut front: Vec<&'r Ex> = call.args.iter().collect();
        while let Some(ex) = front.pop() {
            let line = match ex {
                Ex::Call(own) => own.line,
                Ex::Text(_, line) | Ex::Sum(_, line) => *line,
                _ => 0,
            };
            if places.contains(&Place::line(self.code.paths[id.file], line)) {
                return true;
            }
            front.extend(ex.inner());
        }
        false
    }

    /// `count = lambda sql: conn.execute(sql)`: the text of each `count(…)`.
    fn in_lambda(&self, calls: &[(Id, &'r Call)], id: Id, call: &'r Call, found: &mut Unread) {
        let mut is_called = false;
        for (_, own) in calls.iter().filter(|own| own.0 == id) {
            let Some(Value::Bound(Bound {
                value: Some(value), ..
            })) = self.code.value(&own.callee, id, 0)
            else {
                continue;
            };
            if let Some(text) = own.args.first().filter(|_| is_in(call, value)) {
                is_called = true;
                found.add(&self.said(text, id, 0), (id, own.line));
            }
        }
        if !is_called {
            found.unknown.insert((id, call.line));
        }
    }

    /// `def all(sql): conn.execute(sql)`: each caller says the text, or its
    /// own caller. When no caller is on the way, nobody says it.
    fn callers(
        &self,
        calls: &[(Id, &'r Call)],
        mut given: BTreeMap<(Id, usize), BTreeSet<At>>,
        found: &mut Unread,
    ) {
        let calls = calls.iter().map(|(from, call)| {
            let mut to = BTreeSet::new();
            self.runs(&call.callee, *from, true, 0, &mut to);
            (*from, *call, to)
        });
        let calls: Vec<_> = calls.filter(|own| !own.2.is_empty()).collect();
        let mut front: Vec<(Id, usize)> = given.keys().copied().collect();
        while let Some((of, place)) = front.pop() {
            let mut is_called = false;
            for (from, call, _) in calls.iter().filter(|own| own.2.contains(&of)) {
                let Some(text) = self.argument(call, of, place) else {
                    // The function has a value of its own, or `*args` has it.
                    continue;
                };
                is_called = true;
                match self.said(text, *from, 0) {
                    Said::Given(of, place) => {
                        let at = (*from, call.line);
                        given.entry((of, place)).or_insert_with(|| {
                            front.push((of, place));
                            BTreeSet::from([at])
                        });
                    }
                    said => found.add(&said, (*from, call.line)),
                }
            }
            if !is_called {
                found.unknown.extend(given[&(of, place)].iter().copied());
            }
        }
    }

    /// True when a file of the code imports one of these libraries.
    fn imports(&self, all: &[&str]) -> bool {
        (0..self.code.outlines.len()).any(|file| self.file_imports(file, all))
    }

    pub(super) fn file_imports(&self, file: usize, all: &[&str]) -> bool {
        let functions = self.code.outlines[file].functions.iter();
        let mut binds = functions.flat_map(|own| &own.binds);
        binds.any(|(_, bind)| match bind {
            Bind::Import(full) => all.contains(&full.split('.').next().unwrap_or_default()),
            _ => false,
        })
    }

    /// The text that this call gives to a database.
    fn asked(&self, call: &'r Call, scope: Id, fetches: bool) -> Option<&'r Ex> {
        let Ex::Field(on, name) = &call.callee else {
            return None;
        };
        let name = name.as_str();
        if !ASKS.contains(&name) && !(fetches && FETCHES.contains(&name)) {
            return None;
        }
        let named = ["sql", "query", "statement", "operation"];
        let named = named.iter().find_map(|own| call.of(own));
        let text = call.args.first().or(named)?;
        // A function of the app: the map follows it.
        let is_own = matches!(
            self.code.value(&call.callee, scope, 0),
            Some(Value::Function(_))
        );
        (!is_own && self.is_database(on, scope, 0)).then_some(text)
    }

    pub(super) fn is_database(&self, on: &'r Ex, scope: Id, depth: usize) -> bool {
        let is_named = |name: &str| {
            let name = name.to_lowercase();
            name.split('_').any(|own| NAMES.contains(&own))
        };
        match on {
            Ex::Name(name) if is_named(name) => true,
            Ex::Field(_, name) if is_named(name) => true,
            Ex::Name(_) | Ex::Field(..) if depth < 4 => match self.code.value(on, scope, 0) {
                Some(Value::Bound(Bound {
                    value: Some(value),
                    scope,
                    each: false,
                    ..
                })) => self.is_database(value, scope, depth + 1),
                _ => false,
            },
            Ex::Call(call) => self.is_database(&call.callee, scope, depth + 1),
            _ => false,
        }
    }

    /// The value that a call gives to this parameter.
    fn argument(&self, call: &'r Call, of: Id, place: usize) -> Option<&'r Ex> {
        let parameters = &self.code.function(of).parameters;
        let own = |name: &str| parameters.first().is_some_and(|own| own.name == name);
        let is_method = matches!(call.callee, Ex::Field(..)) && (own("self") || own("cls"));
        let at = place.checked_sub(usize::from(is_method))?;
        call.args
            .get(at)
            .or_else(|| call.of(&parameters[place].name))
    }
}
