//! The table that an expression names, and the table of the row that it is.

use super::super::code::{Bound, Code, Id, Type, Value};
use super::super::outline::{Call, Ex};
use super::{Named, Tables, library};

/// The most expressions that one row goes through.
const DEEPEST: usize = 60;

/// The types of many values: `list[User]`.
const MANY: [&str; 7] = [
    "Collection",
    "Iterable",
    "List",
    "Sequence",
    "list",
    "set",
    "tuple",
];

/// The methods that run a query and give its rows.
pub(super) const RUNS: [&str; 8] = [
    "exec",
    "execute",
    "fetch_all",
    "fetch_one",
    "scalar",
    "scalars",
    "stream",
    "stream_scalars",
];

/// The functions of Python that give the values that they get.
const SAME: [&str; 6] = ["list", "next", "reversed", "set", "sorted", "tuple"];

impl<'r> Tables<'r> {
    /// The table that an expression names, with no `cls`.
    pub(super) fn table(&self, code: &Code<'r>, ex: &'r Ex, scope: Id) -> Option<usize> {
        match self.named(code, ex, scope, 0)? {
            Named::Table(at) => Some(at),
            Named::Own => None,
        }
    }

    /// `User`, `User.__table__`, `aliased(User)`, `movies`, `cls`.
    pub(in crate::request) fn named(
        &self,
        code: &Code<'r>,
        ex: &'r Ex,
        scope: Id,
        depth: usize,
    ) -> Option<Named> {
        if depth > DEEPEST {
            return None;
        }
        match ex {
            Ex::Name(name) if name == "cls" => self.own_class(code, scope),
            Ex::Field(on, name) if name == "__table__" => self.named(code, on, scope, depth + 1),
            Ex::Field(on, name) if name == "__class__" && on.last() == "self" => {
                self.own_class(code, scope)
            }
            Ex::Call(call) => match (call.callee.last(), &call.callee, call.args.first()) {
                ("aliased" | "with_polymorphic", _, Some(first)) => {
                    self.named(code, first, scope, depth + 1)
                }
                ("type", _, Some(Ex::Name(name))) if name == "self" => self.own_class(code, scope),
                ("alias", Ex::Field(on, _), _) => self.named(code, on, scope, depth + 1),
                _ => None,
            },
            Ex::Name(_) | Ex::Field(..) => match code.value(ex, scope, 0)? {
                Value::Class(class) => self.of_class(class).map(Named::Table),
                Value::Bound(Bound {
                    value: Some(own),
                    scope,
                    each: false,
                    ..
                }) => match own {
                    Ex::Call(call) if self.of_call(call).is_some() => self.of_call(call),
                    own => self.named(code, own, scope, depth + 1),
                },
                _ => None,
            },
            _ => None,
        }
    }

    /// The class of the method that the code is in.
    fn own_class(&self, code: &Code<'r>, scope: Id) -> Option<Named> {
        match code.name("cls", scope, 0)? {
            Value::Object(class) => Some(self.of_class(class).map_or(Named::Own, Named::Table)),
            _ => None,
        }
    }

    fn of_call(&self, call: &Call) -> Option<Named> {
        self.by_call
            .get(&std::ptr::from_ref(call))
            .copied()
            .map(Named::Table)
    }

    /// The table of the rows of a written type.
    fn of_type(&self, code: &Code<'r>, ex: &'r Ex, scope: Id, depth: usize) -> Option<Named> {
        if depth > DEEPEST {
            return None;
        }
        match ex {
            Ex::Index(on, args) if MANY.contains(&on.last()) => {
                return self.of_type(code, args.first()?, scope, depth + 1);
            }
            Ex::Index(_, args) => {
                if let Some(own) = args
                    .first()
                    .and_then(|own| self.of_type(code, own, scope, depth + 1))
                {
                    return Some(own);
                }
            }
            Ex::Either(all) => {
                return all
                    .iter()
                    .find_map(|own| self.of_type(code, own, scope, depth + 1));
            }
            Ex::Name(name) if name == "Self" => {
                return self.own_class(code, scope);
            }
            _ => {}
        }
        match code.type_of(ex, scope, 0)? {
            Type::Class(class) => self.of_class(class).map(Named::Table),
            Type::Lib(_) => None,
        }
    }

    /// The table of the row, or of the rows, that an expression is.
    pub(super) fn row(&self, code: &Code<'r>, ex: &'r Ex, scope: Id) -> Option<Named> {
        self.row_in(code, ex, scope, 0, 0)
    }

    /// `at` is the place in a row of a query: `for chat, user in …`.
    fn row_in(
        &self,
        code: &Code<'r>,
        ex: &'r Ex,
        scope: Id,
        at: usize,
        depth: usize,
    ) -> Option<Named> {
        if depth > DEEPEST {
            return None;
        }
        // A name with many values, each from the one before it, is read one time.
        let key = (std::ptr::from_ref(ex), scope, at);
        if let Some(own) = self.rows.borrow().get(&key) {
            return *own;
        }
        self.rows.borrow_mut().insert(key, None);
        let own = self.row_of(code, ex, scope, at, depth);
        self.rows.borrow_mut().insert(key, own);
        own
    }

    fn row_of(
        &self,
        code: &Code<'r>,
        ex: &'r Ex,
        scope: Id,
        at: usize,
        depth: usize,
    ) -> Option<Named> {
        let deep = |ex: &'r Ex| self.row_in(code, ex, scope, at, depth + 1);
        match ex {
            Ex::Name(name) if name == "self" => self.own_class(code, scope),
            Ex::Name(name) => {
                let mut all = code.all_of(name, scope).into_iter();
                all.find_map(|own| self.of_value(code, &own, at, depth + 1))
            }
            Ex::Field(on, name) => {
                if let Some(Named::Table(own)) = deep(on) {
                    let mut relations = self.all[own].relations.iter();
                    return relations
                        .find(|own| own.name == *name)
                        .map(|own| Named::Table(own.to));
                }
                self.of_value(code, &code.value(ex, scope, 0)?, at, depth + 1)
            }
            // An item of a row that the outline wrote: `value[at]`.
            Ex::Index(on, keys) => {
                let is_item = !keys.is_empty() && keys.iter().all(|own| *own == Ex::Hole);
                let at = if is_item { keys.len() - 1 } else { at };
                self.row_in(code, on, scope, at, depth + 1)
            }
            Ex::Either(all) | Ex::Many(all) => all.iter().find_map(deep),
            Ex::List(all) => all.first().and_then(deep),
            Ex::Call(call) => self.of_result(code, call, scope, at, depth + 1),
            _ => None,
        }
    }

    fn of_value(
        &self,
        code: &Code<'r>,
        value: &Value<'r>,
        at: usize,
        depth: usize,
    ) -> Option<Named> {
        match value {
            Value::Parameter(function, place) => {
                let own = &code.function(*function).parameters[*place];
                self.of_type(code, own.of.as_ref()?, *function, 0)
            }
            Value::Bound(Bound {
                value, of, scope, ..
            }) => {
                let written = of.and_then(|of| self.of_type(code, of, *scope, 0));
                written.or_else(|| self.row_in(code, (*value)?, *scope, at, depth + 1))
            }
            Value::Object(class) => self.of_class(*class).map(Named::Table),
            _ => None,
        }
    }

    /// The rows that a call gives.
    fn of_result(
        &self,
        code: &Code<'r>,
        call: &'r Call,
        scope: Id,
        at: usize,
        depth: usize,
    ) -> Option<Named> {
        if let Some(own) = self.named(code, &call.callee, scope, 0) {
            return Some(own);
        }
        let deep = |ex: &'r Ex| self.row_in(code, ex, scope, at, depth + 1);
        let name = call.callee.last();
        let first = call.args.first();
        if let Ex::Name(_) = call.callee {
            if name == "cast" && call.args.len() > 1 {
                let own = self.of_type(code, &call.args[0], scope, 0);
                return own.or_else(|| deep(&call.args[1]));
            }
            if SAME.contains(&name) {
                return deep(first?);
            }
        }
        if let Some(Value::Function(id)) = code.value(&call.callee, scope, 0) {
            let own = code.function(id);
            // `-> Self`, `select(cls)`: the class of the call.
            let told = |own: Option<Named>| match own {
                Some(Named::Own) => self.receiver(code, &call.callee, scope),
                own => own,
            };
            if let Some(of) = &own.gives_type {
                return told(self.of_type(code, of, id, 0));
            }
            let mut gives = own.gives.iter();
            return told(gives.find_map(|ex| self.row_in(code, ex, id, at, depth + 1)));
        }
        let is_select = name == "select" && library(code, &call.callee, scope, 0).is_some();
        if is_select || ["get", "get_one", "query"].contains(&name) {
            let own = call
                .args
                .get(if is_select || name == "query" { at } else { 0 })?;
            return self.named(code, own, scope, 0);
        }
        let Ex::Field(on, _) = &call.callee else {
            return None;
        };
        // `session.scalars(query)`, but not `result.scalars()`.
        if let Some(first) = first.filter(|_| RUNS.contains(&name) || name == "merge") {
            return deep(first);
        }
        // `User.model_validate(…)`, `….scalars().first()`.
        self.named(code, on, scope, 0).or_else(|| deep(on))
    }

    /// The table before the name of a method: `User.get`, `user.save`.
    pub(super) fn receiver(&self, code: &Code<'r>, callee: &'r Ex, scope: Id) -> Option<Named> {
        let Ex::Field(on, _) = callee else {
            return None;
        };
        let own = self.named(code, on, scope, 0);
        own.or_else(|| self.row(code, on, scope))
    }
}
