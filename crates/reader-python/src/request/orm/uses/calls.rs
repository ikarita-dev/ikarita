//! The calls of a function: a query, a method of a session, and a method of
//! a class or of a row.

use ikarita_model::TableAccess::{Read, Write};

use super::super::super::code::{Bound, Value};
use super::super::super::outline::{Call, Ex};
use super::super::{Named, end, library};
use super::{Query, Reader, WRITES};

/// The methods of a session that get rows.
const KEEPS: [&str; 6] = [
    "add",
    "add_all",
    "bulk_save_objects",
    "delete",
    "expunge",
    "merge",
];
/// The methods that get a class: `query.join(User)`.
const TAKES: [&str; 10] = [
    "add_columns",
    "add_entity",
    "from_statement",
    "join",
    "join_from",
    "outerjoin",
    "outerjoin_from",
    "select_from",
    "using",
    "with_entities",
];

impl<'r> Reader<'_, 'r> {
    pub(super) fn call(&mut self, call: &'r Call, query: Query) {
        let line = call.line;
        let named = || call.named.iter().map(|own| &own.1);
        if let Some(full) = library(self.code, &call.callee, self.scope, 0) {
            let own = end(&full);
            if WRITES.contains(&own) {
                match call.args.first().map(|first| (self.named(first), first)) {
                    Some((Some(table), _)) => self.writes(table, line),
                    Some((None, first)) => self.unknown(first, line),
                    None => {}
                }
                self.all(call.args.iter().skip(1).chain(named()), line, query);
                return;
            }
            let is_select = own == "select";
            for arg in &call.args {
                match self.named(arg) {
                    Some(table) if is_select => self.whole(table, line),
                    Some(table) => self.add(table, Read, line),
                    None => {
                        if is_select {
                            self.unknown(arg, line);
                        }
                        // `select(func.count(User.id))`.
                        let query = if is_select { Query::Gives } else { query };
                        self.read(arg, line, query);
                    }
                }
            }
            self.all(named(), line, query);
            return;
        }
        let Ex::Field(on, name) = &call.callee else {
            self.function(call, line);
            self.all(call.args.iter().chain(named()), line, query);
            return;
        };
        let name = name.as_str();
        if let Some(table) = self.core(on, name) {
            match name {
                "select" => self.whole(table, line),
                _ => self.writes(table, line),
            }
            self.all(call.args.iter().chain(named()), line, Query::Writes(table));
            return;
        }
        // `query(User).filter(…).delete()`.
        if ["delete", "update"].contains(&name)
            && let Some(table) = self.queried(on)
        {
            match table {
                Some(table) => self.writes(table, line),
                None => {
                    self.open(line);
                }
            }
            self.read(on, line, query);
            self.all(call.args.iter().chain(named()), line, Query::Where);
            return;
        }
        self.receives(call, line);
        if (self.is_session)(on, self.scope) && self.session(name, call, line) {
            return;
        }
        // The conditions belong to the query at the start of the chain.
        let own = match self.query(on, 0) {
            Query::None => query,
            // `select(func.count()).where(User.id == 1)`.
            own => own,
        };
        self.read(on, line, query);
        for arg in call.args.iter().chain(named()) {
            let all = match arg {
                Ex::List(all) => all.iter().collect(),
                arg => vec![arg],
            };
            for arg in all {
                match self.named(arg) {
                    Some(table) if TAKES.contains(&name) => self.add(table, Read, line),
                    _ => self.read(arg, line, own),
                }
            }
        }
    }

    /// `setattr(user, key, value)`.
    fn function(&mut self, call: &'r Call, line: u32) {
        if call.callee.last() == "setattr"
            && let Some(own) = call.args.first()
            && let Some(own) = self.tables.row(self.code, own, self.scope)
        {
            self.add(own, Write, line);
        }
    }

    fn writes(&mut self, own: Named, line: u32) {
        self.add(own, Write, line);
        self.found.written.insert(own);
    }

    /// The table of `query(User)…`; None inside when the code does not say it.
    fn queried(&self, ex: &'r Ex) -> Option<Option<Named>> {
        let Ex::Call(call) = ex else {
            return None;
        };
        let Ex::Field(on, name) = &call.callee else {
            return None;
        };
        if name == "query" && (self.is_session)(on, self.scope) {
            return Some(call.args.first().and_then(|own| self.named(own)));
        }
        self.queried(on)
    }

    /// The method of a class that is no table, or of a row whose class only
    /// a query says.
    fn receives(&mut self, call: &'r Call, line: u32) {
        let receiver = self.tables.receiver(self.code, &call.callee, self.scope);
        let (Some(receiver), Ex::Field(_, name)) = (receiver, &call.callee) else {
            return;
        };
        let known = self.code.value(&call.callee, self.scope, 0);
        let to = match (known, receiver) {
            (Some(Value::Function(id)), _) => Some(id),
            (None, Named::Table(at)) => {
                let class = self.tables.all[at].class;
                let own = class.and_then(|class| self.code.of_class(class, name, 0));
                match own {
                    Some(Value::Function(id)) => {
                        self.found.methods.insert(id);
                        Some(id)
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        if let Some(to) = to {
            self.found.received.insert((to, receiver, line));
        }
        // SQLModel: a new value for each field.
        if name == "sqlmodel_update" {
            self.add(receiver, Write, line);
        }
    }

    /// The methods of a session; true when no other rule holds.
    fn session(&mut self, name: &str, call: &'r Call, line: u32) -> bool {
        let Some(first) = call.args.first() else {
            return false;
        };
        if name.starts_with("bulk_") && name != "bulk_save_objects" {
            match self.named(first) {
                Some(own) => self.writes(own, line),
                None => {
                    self.open(line);
                }
            }
            return true;
        }
        if KEEPS.contains(&name) {
            match self.tables.row(self.code, first, self.scope) {
                Some(own) if name != "expunge" => {
                    self.add(own, Write, line);
                    if name == "delete" {
                        self.found.removed.insert((own, line));
                    }
                }
                None if name != "expunge" && !matches!(first, Ex::Text(..) | Ex::Sum(..)) => {
                    self.open(line);
                }
                _ => {}
            }
            self.read(first, line, Query::None);
            return true;
        }
        match name {
            "refresh" => {
                if let Some(own) = self.tables.row(self.code, first, self.scope) {
                    self.whole(own, line);
                }
                true
            }
            // `session.get(User, key)`, but not `client.get(url)`.
            "get" | "get_one" if call.args.len() < 2 => false,
            "get" | "get_one" | "query" => {
                let is_query = name == "query";
                let all = if is_query {
                    &call.args[..]
                } else {
                    &call.args[..1]
                };
                for arg in all {
                    match self.named(arg) {
                        Some(own) => self.whole(own, line),
                        None => {
                            self.unknown(arg, line);
                            self.read(arg, line, Query::Gives);
                        }
                    }
                }
                let rest = call.args.iter().skip(all.len());
                let named = call.named.iter().map(|own| &own.1);
                self.all(rest.chain(named), line, Query::None);
                true
            }
            _ => false,
        }
    }

    fn open(&mut self, line: u32) {
        if self.is_beside {
            self.found.open.insert(line);
        }
    }

    /// A query of a class that a value has: `select(self.model)`.
    fn unknown(&mut self, ex: &'r Ex, line: u32) {
        let is_open = match ex {
            Ex::Name(_) | Ex::Field(..) => match self.code.value(ex, self.scope, 0) {
                Some(Value::Parameter(..)) => true,
                Some(Value::Class(class)) => self.tables.unnamed.contains(&class),
                // `self.model` with `self.model = model` in `__init__`.
                Some(Value::Bound(Bound {
                    value: Some(own @ Ex::Name(_)),
                    scope,
                    each: false,
                    ..
                })) => matches!(self.code.value(own, scope, 0), Some(Value::Parameter(..))),
                None => !matches!(ex, Ex::Field(on, _) if self.is_known(on)),
                _ => false,
            },
            _ => false,
        };
        if is_open {
            self.open(line);
        }
    }

    /// True for a value that the code makes: `saved.c.id` of a subquery.
    fn is_known(&self, ex: &'r Ex) -> bool {
        match ex {
            Ex::Field(on, _) => self.is_known(on),
            ex => self.named(ex).is_some() || self.code.value(ex, self.scope, 0).is_some(),
        }
    }
}
