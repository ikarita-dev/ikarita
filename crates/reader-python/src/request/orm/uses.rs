//! What a function reads and writes with SQLAlchemy (33l).

use std::collections::BTreeSet;

use ikarita_model::TableAccess::{self, Read, Write};

use super::super::code::{Code, Id};
use super::super::outline::Ex;
use super::{Named, Tables, end, library};

mod calls;

/// The uses of one function, each with its line.
#[derive(Debug, Default)]
pub(in crate::request) struct Uses {
    pub tables: BTreeSet<(Named, TableAccess, u32)>,
    /// The reads of whole rows: they bring the rows of an eager relation.
    pub whole: BTreeSet<(Named, u32)>,
    /// `session.delete(user)`.
    pub removed: BTreeSet<(Named, u32)>,
    /// A query or a row whose table the code does not say.
    pub open: BTreeSet<u32>,
    /// A method of a class that is no table, with the class of the call.
    pub received: BTreeSet<(Id, Named, u32)>,
    /// The methods of a row: `user.save()`.
    pub methods: BTreeSet<Id>,
    /// Columns in a condition with no query around it.
    loose: BTreeSet<(Named, u32)>,
    /// The tables that a query writes.
    written: BTreeSet<Named>,
}

/// The query around an expression.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Query {
    None,
    /// The columns that a query gives: each one is a read.
    Gives,
    /// The conditions of a query that names its tables.
    Where,
    /// The conditions of a query of this table.
    Writes(Named),
}

const WRITES: [&str; 3] = ["delete", "insert", "update"];
struct Reader<'a, 'r> {
    tables: &'a Tables<'r>,
    code: &'a Code<'r>,
    scope: Id,
    is_session: &'a dyn Fn(&'r Ex, Id) -> bool,
    /// True in a file that imports SQLAlchemy or SQLModel.
    is_beside: bool,
    found: Uses,
}

impl<'r> Tables<'r> {
    pub(in crate::request) fn uses(
        &self,
        code: &Code<'r>,
        scope: Id,
        is_session: &dyn Fn(&'r Ex, Id) -> bool,
        is_beside: bool,
    ) -> Uses {
        let own = code.function(scope);
        let mut reader = Reader {
            tables: self,
            code,
            scope,
            is_session,
            is_beside,
            found: Uses::default(),
        };
        for ex in &own.runs {
            reader.read(ex, own.line, Query::None);
        }
        let is_start = own.name.ends_with(".__init__");
        for (on, name, line) in &own.sets {
            if is_start && on.last() == "self" {
                continue;
            }
            match self.row(code, on, scope) {
                Some(Named::Table(at)) if !self.all[at].has(name) => {}
                Some(own) => reader.add(own, Write, *line),
                None => {}
            }
        }
        let mut found = reader.found;
        // `links = (Tag.user_id == user, …)` is a condition of the query that
        // writes the table, when the function has one.
        for (own, line) in std::mem::take(&mut found.loose) {
            let is_known = |access| {
                found
                    .tables
                    .iter()
                    .any(|(table, how, _)| (*table, *how) == (own, access))
            };
            if !found.written.contains(&own) && !is_known(Read) {
                found.tables.insert((own, Read, line));
            }
        }
        found
    }
}

impl<'r> Reader<'_, 'r> {
    fn add(&mut self, own: Named, access: TableAccess, line: u32) {
        self.found.tables.insert((own, access, line));
    }

    fn whole(&mut self, own: Named, line: u32) {
        self.add(own, Read, line);
        self.found.whole.insert((own, line));
    }

    fn named(&self, ex: &'r Ex) -> Option<Named> {
        self.tables.named(self.code, ex, self.scope, 0)
    }

    fn all(&mut self, all: impl IntoIterator<Item = &'r Ex>, line: u32, query: Query) {
        for ex in all {
            self.read(ex, line, query);
        }
    }

    fn read(&mut self, ex: &'r Ex, line: u32, query: Query) {
        match ex {
            Ex::Call(call) => self.call(call, query),
            Ex::Sum(parts, own) => self.all(parts, *own, query),
            Ex::Field(on, name) => self.field(on, name, line, query),
            ex => self.all(ex.inner(), line, query),
        }
    }

    /// `User.email`, `user.items`.
    fn field(&mut self, on: &'r Ex, name: &str, line: u32, query: Query) {
        if name.starts_with("__") {
            return;
        }
        // `movies.c.id`.
        let on = match on {
            Ex::Field(inner, own) if own == "c" || own == "columns" => inner,
            on => on,
        };
        let line = match on {
            Ex::Call(call) => call.line,
            _ => line,
        };
        let named = self.named(on);
        let is_class = named.is_some();
        let own = named.or_else(|| match on {
            Ex::Name(_) | Ex::Field(..) | Ex::Call(_) => self.tables.row(self.code, on, self.scope),
            _ => None,
        });
        if let Some(own @ Named::Table(at)) = own {
            let table = &self.tables.all[at];
            if let Some(relation) = table.relations.iter().find(|own| own.name == name) {
                let all = [Some(relation.to), relation.between];
                for to in all.into_iter().flatten() {
                    self.whole(Named::Table(to), line);
                }
            }
            if is_class && table.has(name) {
                self.column(own, line, query);
                return;
            }
        }
        if let (Some(own @ Named::Own), Query::Gives) = (own, query) {
            self.column(own, line, query);
            return;
        }
        if !is_class {
            self.read(on, line, query);
        }
    }

    fn column(&mut self, own: Named, line: u32, query: Query) {
        match query {
            Query::Gives => self.add(own, Read, line),
            Query::Writes(table) if table == own => {}
            Query::Writes(_) => self.add(own, Read, line),
            Query::Where | Query::None => {
                self.found.loose.insert((own, line));
            }
        }
    }

    /// The query that a chain of calls starts from: `select(User).where(…)`.
    fn query(&self, ex: &'r Ex, depth: usize) -> Query {
        let Ex::Call(call) = ex else {
            return Query::None;
        };
        let name = call.callee.last();
        let named = || call.args.iter().any(|own| self.names_a_table(own));
        if library(self.code, &call.callee, self.scope, 0).is_some() {
            let full = library(self.code, &call.callee, self.scope, 0).unwrap_or_default();
            return match end(&full) {
                "select" | "exists" if named() => Query::Where,
                "select" | "exists" => Query::Gives,
                own if WRITES.contains(&own) => {
                    let table = call.args.first().and_then(|own| self.named(own));
                    table.map_or(Query::None, Query::Writes)
                }
                _ => Query::None,
            };
        }
        let Ex::Field(on, _) = &call.callee else {
            return Query::None;
        };
        if let Some(own) = self.core(on, name) {
            return if name == "select" {
                Query::Where
            } else {
                Query::Writes(own)
            };
        }
        match name {
            "query" => Query::Where,
            "select_from" if depth < 40 && named() => Query::Where,
            _ if depth < 40 => self.query(on, depth + 1),
            _ => Query::None,
        }
    }

    fn names_a_table(&self, ex: &'r Ex) -> bool {
        self.named(ex).is_some()
            || matches!(ex, Ex::Field(on, _) if self.named(on).is_some())
            || ex.inner().into_iter().any(|own| self.names_a_table(own))
    }

    /// `User.__table__.delete()`, `movies.insert()`.
    fn core(&self, on: &'r Ex, name: &str) -> Option<Named> {
        if name != "select" && !WRITES.contains(&name) {
            return None;
        }
        let own = self.named(on)?;
        let is_core = match own {
            Named::Table(at) => self.tables.all[at].class.is_none(),
            Named::Own => false,
        };
        (is_core || on.last() == "__table__").then_some(own)
    }
}
