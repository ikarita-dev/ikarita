//! What the functions of a request do with SQLAlchemy (33l): their own uses,
//! the ones of a method of a base, and the relations that bring more rows.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{FunctionLines, Place, StepFact, Stop, TableAccess, TableFact};

use super::super::code::{Bound, Id, Type, Value};
use super::super::orm::{Named, Uses};
use super::super::outline::Ex;
use super::unread::BUILD;
use super::{Own, Reach};

/// The last word of the name of a session.
const SESSIONS: [&str; 5] = ["db", "dbsession", "sess", "session", "sessionlocal"];

/// True for a session of SQLAlchemy or SQLModel, or what makes one.
fn is_library(full: &str) -> bool {
    let end = full.rsplit('.').next().unwrap_or_default().to_lowercase();
    full.starts_with("sql") && (end.ends_with("session") || end.ends_with("sessionmaker"))
}

/// What a method does with its own class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Does {
    Uses(TableAccess),
    /// It reads whole rows.
    Whole,
    Removes,
}

/// A relation that SQLAlchemy follows by itself: the table, its relation, and
/// true when the code removes a row.
pub(super) type Relation = (usize, usize, bool);

/// The uses of each function, kept.
#[derive(Default)]
pub(in crate::request) struct Kept {
    does: HashMap<Id, BTreeSet<Does>>,
}

impl<'r> Reach<'_, 'r> {
    fn uses(&self, id: Id) -> Uses {
        let is_session = |on: &'r Ex, scope: Id| self.is_session(on, scope);
        // A row that nobody knows is a gap only beside SQLAlchemy: other objects
        // have a `get` and an `add` too.
        let is_beside = self.file_imports(id.file, &BUILD);
        self.orm.uses(self.code, id, &is_session, is_beside)
    }

    /// `work: AsyncSession`, `with Session(engine) as work`, or a name that says
    /// a session when the code says nothing else of it.
    fn is_session(&self, on: &'r Ex, scope: Id) -> bool {
        self.known_session(on, scope, 0).unwrap_or_else(|| {
            let on = match on {
                Ex::Call(call) => &call.callee,
                on => on,
            };
            let name = on.last().to_lowercase();
            SESSIONS.contains(&name.rsplit('_').next().unwrap_or_default())
        })
    }

    /// What the code says of a value: a session, another thing, or nothing.
    fn known_session(&self, on: &'r Ex, scope: Id, depth: usize) -> Option<bool> {
        let is_type = |of: &'r Ex, scope: Id| {
            Some(match self.code.type_of(of, scope, 0)? {
                Type::Lib(full) => is_library(&full),
                Type::Class(_) => false,
            })
        };
        if let Ex::Call(call) = on {
            return self.known_session(&call.callee, scope, depth);
        }
        match self.code.value(on, scope, 0)? {
            Value::Parameter(id, place) => {
                is_type(self.code.function(id).parameters[place].of.as_ref()?, id)
            }
            Value::Bound(Bound {
                of: Some(of),
                scope,
                ..
            }) => is_type(of, scope),
            // `ClientSession()` of aiohttp has a `delete` too.
            Value::Bound(Bound {
                value: Some(value @ Ex::Call(_)),
                scope,
                ..
            }) if depth < 6 => self.known_session(value, scope, depth + 1),
            Value::Made(full, ..) | Value::Lib(full) => Some(is_library(&full)),
            Value::Object(_) | Value::Class(_) => Some(false),
            _ => None,
        }
    }

    /// True for a query of SQLAlchemy whose tables `uses` finds where the code
    /// makes it: `select(User)…`, and what a function of the app gives.
    pub(super) fn is_query(&self, ex: &'r Ex, scope: Id, depth: usize) -> bool {
        if self.orm.is_empty() || depth > 40 {
            return false;
        }
        let deep = |ex: &'r Ex| self.is_query(ex, scope, depth + 1);
        match ex {
            Ex::Name(name) => self
                .code
                .all_of(name, scope)
                .into_iter()
                .any(|own| match own {
                    Value::Bound(Bound {
                        value: Some(value),
                        scope,
                        ..
                    }) => self.is_query(value, scope, depth + 8),
                    _ => false,
                }),
            Ex::Call(call) => match self.code.value(&call.callee, scope, 0) {
                Some(Value::Function(_)) => true,
                Some(Value::Lib(full)) => full.starts_with("sql") && !full.ends_with(".text"),
                _ => {
                    let is_table = |ex: &'r Ex| self.orm.named(self.code, ex, scope, 0).is_some();
                    call.args.first().is_some_and(is_table) || deep(&call.callee)
                }
            },
            Ex::Field(on, _) if self.orm.named(self.code, on, scope, 0).is_some() => true,
            Ex::Field(on, _) | Ex::Index(on, _) => deep(on),
            Ex::Either(all) => all.iter().any(deep),
            _ => false,
        }
    }

    /// Adds what a function does with the tables of SQLAlchemy.
    pub(super) fn orm(&self, id: Id, own: &mut Own) {
        if self.orm.is_empty() && self.orm.unnamed.is_empty() {
            return;
        }
        let uses = self.uses(id);
        let place = |line: u32| Place::line(self.code.paths[id.file], line);
        let mut add = |table: usize, does: Does, line: u32| match does {
            Does::Uses(access) => {
                let name = self.orm.all[table].name.clone();
                own.tables.insert((name, access, place(line)));
            }
            Does::Whole | Does::Removes => {
                let is_removed = does == Does::Removes;
                let all = self.orm.all[table].relations.iter().enumerate();
                let all = all.filter(|own| {
                    if is_removed {
                        own.1.on_delete
                    } else {
                        own.1.is_eager
                    }
                });
                own.relations
                    .extend(all.map(|(at, _)| (table, at, is_removed)));
            }
        };
        let tables = uses
            .tables
            .iter()
            .map(|(table, access, line)| (*table, Does::Uses(*access), *line));
        let whole = uses
            .whole
            .iter()
            .map(|(table, line)| (*table, Does::Whole, *line));
        let removed = uses
            .removed
            .iter()
            .map(|(table, line)| (*table, Does::Removes, *line));
        for (table, does, line) in tables.chain(whole).chain(removed) {
            if let Named::Table(table) = table {
                add(table, does, line);
            }
        }
        for (to, table, line) in &uses.received {
            if let Named::Table(table) = table {
                for does in self.does(*to) {
                    add(*table, does, *line);
                }
            }
        }
        own.open.extend(uses.open.iter().map(|line| place(*line)));
        own.functions.extend(uses.methods);
    }

    /// What a method does with `cls` or `self` when its class is no table.
    fn does(&self, id: Id) -> BTreeSet<Does> {
        if let Some(own) = self.kept.borrow().does.get(&id) {
            return own.clone();
        }
        // A method that runs itself.
        self.kept.borrow_mut().does.insert(id, BTreeSet::new());
        let uses = self.uses(id);
        let is_own = |own: &Named| *own == Named::Own;
        let tables = uses.tables.iter().filter(|own| is_own(&own.0));
        let mut found: BTreeSet<Does> = tables.map(|own| Does::Uses(own.1)).collect();
        found.extend(
            uses.whole
                .iter()
                .filter(|own| is_own(&own.0))
                .map(|_| Does::Whole),
        );
        found.extend(
            uses.removed
                .iter()
                .filter(|own| is_own(&own.0))
                .map(|_| Does::Removes),
        );
        for (to, _, _) in uses.received.iter().filter(|own| is_own(&own.1)) {
            found.extend(self.does(*to));
        }
        self.kept.borrow_mut().does.insert(id, found.clone());
        found
    }

    /// The relations, each one as a step of its own: its line is the only one
    /// that says why a request uses the table.
    pub(super) fn relations(
        &self,
        first: BTreeMap<Relation, BTreeSet<Stop>>,
        steps: &mut BTreeSet<StepFact>,
        tables: &mut BTreeSet<TableFact>,
    ) -> Vec<FunctionLines> {
        let mut lines = BTreeMap::new();
        let mut front: Vec<(Relation, Stop)> = first
            .into_iter()
            .flat_map(|(own, from)| from.into_iter().map(move |from| (own, from)))
            .collect();
        while let Some(((table, at, is_removed), from)) = front.pop() {
            let own = &self.orm.all[table].relations[at];
            let class = &self.code.class(own.class).name;
            let name = format!("{class}.{}", own.name);
            let member = if is_removed {
                format!("{name} on delete")
            } else {
                name.clone()
            };
            let path = self.code.paths[own.class.file];
            let stop = Stop::member(path, &member);
            steps.insert(StepFact {
                from,
                to: stop.clone(),
                sure: true,
            });
            let is_new = lines.insert(
                stop.clone(),
                FunctionLines {
                    at: stop.clone(),
                    name,
                    first: own.line,
                    last: own.line,
                },
            );
            if is_new.is_some() {
                continue;
            }
            let mut add = |table: usize, access| {
                tables.insert(TableFact {
                    from: stop.clone(),
                    table: self.orm.all[table].name.clone(),
                    access,
                    sure: true,
                    place: Place::line(path, own.line),
                });
            };
            add(own.to, TableAccess::Read);
            if let Some(between) = own.between {
                add(
                    between,
                    if is_removed {
                        TableAccess::Write
                    } else {
                        TableAccess::Read
                    },
                );
            }
            // The rows that point to a removed one go too, or lose their key.
            if is_removed && (own.removes || own.between.is_none()) {
                add(own.to, TableAccess::Write);
            }
            let next = self.orm.all[own.to].relations.iter().enumerate();
            let next = next.filter(|(_, next)| match is_removed {
                true => own.removes && next.on_delete,
                false => next.is_eager,
            });
            front.extend(next.map(|(at, _)| ((own.to, at, is_removed), stop.clone())));
        }
        lines.into_values().collect()
    }
}
