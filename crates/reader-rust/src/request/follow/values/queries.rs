//! The queries whose text the code of a function does not say (35a): a
//! person must know that the tables of an address can miss one. A function
//! that gets the text from its caller leaves the question to the caller.

use std::collections::BTreeSet;

use ikarita_model::Place;

use super::run::Run;
use crate::request::follow::names::{Def, Space};
use crate::request::outline::{At, Names, Step, TextPart, TypeText, is_sql};
use crate::request::words::{BUILDERS, ENTITY_CALLS, QUERY_CALLS, SQL_LIBRARIES};

/// How many steps a text can pass.
const DEEP: usize = 16;

/// Where the text of a query comes from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    /// The code has it: the tables of the text are known, or it is open
    /// itself.
    Fixed,
    /// The parameter with this number.
    Parameter(usize),
    Open,
}

/// The libraries of one crate that ask a database.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Libraries {
    /// One that gets the text of a query.
    pub text: bool,
    /// One that writes the text of a query.
    pub builder: bool,
}

impl Libraries {
    pub(crate) fn of(names: &BTreeSet<String>) -> Self {
        let has = |all: &[&str]| all.iter().any(|name| names.contains(*name));
        Libraries {
            text: has(&SQL_LIBRARIES) || has(&BUILDERS),
            builder: has(&BUILDERS),
        }
    }
}

impl Run<'_, '_> {
    fn libraries(&self) -> Libraries {
        let krate = self.follower.index.modules[self.module].krate;
        let all = self.follower.libraries.get(krate);
        all.copied().unwrap_or_default()
    }

    /// A call of a path: `sqlx::query(sql)`, or a function of the
    /// repository that gets the text.
    pub(super) fn query_call(&mut self, to: At, args: &[Option<At>], line: u32) {
        let Some(Step::Path(names)) = self.steps.get(to as usize) else {
            return;
        };
        let index = self.follower.index;
        let own = match index.resolve(self.module, names, Space::Value) {
            Some(Def::Function(own)) => Some(own),
            Some(Def::Member(ty, name)) => self.follower.methods(ty, &name).0.first().copied(),
            _ => None,
        };
        let number = match own {
            Some(own) => self.follower.text_parameter(own),
            None => {
                let last = names.last().map(String::as_str).unwrap_or_default();
                (self.libraries().text && QUERY_CALLS.contains(&last)).then_some(0)
            }
        };
        if let Some(number) = number {
            self.query(args.get(number).copied().flatten(), line);
        }
    }

    /// The query of a method, with the step of its text.
    pub(super) fn query(&mut self, text: Option<At>, line: u32) {
        match self.origin(text, DEEP) {
            Origin::Fixed => {}
            Origin::Parameter(number) => self.reached.text_parameter = Some(number),
            Origin::Open => {
                self.reached.open.insert(Place::line(self.file, line));
            }
        }
    }

    /// The query of a method of a library: `connection.prepare(sql)`.
    pub(super) fn library_query(&mut self, text: Option<At>, line: u32) {
        if self.libraries().text {
            self.query(text, line);
        }
    }

    /// A query that a library writes: `books::table`, `diesel::update`,
    /// `Query::select`, `Entity::find`. One for each function.
    pub(super) fn built_query(&mut self, names: &Names) {
        let [first, .., last] = names.as_slice() else {
            return;
        };
        if !self.libraries().builder {
            return;
        }
        let index = self.follower.index;
        let is_library = |name: &str| BUILDERS.iter().any(|own| own.replace('-', "_") == name);
        let imported = index.modules[self.module].imports.get(first.as_str());
        let mut imported = imported.into_iter().flatten().filter_map(|own| own.first());
        let of_library = is_library(first) || imported.any(|own| is_library(own));
        let is_query = (of_library && ENTITY_CALLS.contains(&last.as_str()))
            || last == "table"
            || (ENTITY_CALLS.contains(&last.as_str()) && self.is_entity(names));
        if is_query {
            self.reached.open.insert(Place::line(self.file, self.line));
        }
    }

    /// True for a type of the repository with no such function: a macro of
    /// the library writes it.
    fn is_entity(&self, names: &Names) -> bool {
        let found = self
            .follower
            .index
            .resolve(self.module, names, Space::Value);
        matches!(found, Some(Def::Member(ty, name)) if self.follower.methods(ty, &name).0.is_empty())
    }

    fn origin(&self, at: Option<At>, deep: usize) -> Origin {
        let (Some(at), Some(deep)) = (at, deep.checked_sub(1)) else {
            // `let mut sql = …` with a loop: the texts of the function say
            // what the code knows.
            let known = self.steps.iter().any(|step| match step {
                Step::Text(text, _) => {
                    matches!(text.first(), Some(TextPart::Fixed(text)) if is_sql(text))
                }
                _ => false,
            });
            return if known { Origin::Fixed } else { Origin::Open };
        };
        if let Some(number) = self.parameters.iter().position(|own| *own == Some(at)) {
            return Origin::Parameter(number);
        }
        match self.steps.get(at as usize) {
            Some(Step::Text(..) | Step::File(..)) => Origin::Fixed,
            Some(Step::Path(names)) => self.origin_of_path(names),
            Some(Step::Call(to, args, _)) => match self.steps.get(*to as usize) {
                Some(Step::Path(names)) if self.function_of(names).is_some() => {
                    self.origin_of_path(names)
                }
                // `AssertSqlSafe(sql)`.
                _ => self.origin(args.first().copied().flatten(), deep),
            },
            Some(Step::Method(call)) => self.origin(call.on, deep),
            Some(Step::Either(all)) => {
                let all = all.iter().map(|at| self.origin(Some(*at), deep));
                all.reduce(|one, other| if other == Origin::Fixed { one } else { other })
                    .unwrap_or(Origin::Open)
            }
            _ => self.origin(None, deep),
        }
    }

    fn function_of(&self, names: &Names) -> Option<usize> {
        let index = self.follower.index;
        match index.resolve(self.module, names, Space::Value)? {
            Def::Function(own) => Some(own),
            Def::Member(ty, name) => self.follower.methods(ty, &name).0.first().copied(),
            _ => None,
        }
    }

    /// A constant with a text, or a function that makes one.
    fn origin_of_path(&self, names: &Names) -> Origin {
        let index = self.follower.index;
        let with_text = match index.resolve(self.module, names, Space::Value) {
            Some(Def::Constant(_)) => true,
            Some(Def::Member(ty, name)) if index.own_constants.contains_key(&(ty, &*name)) => true,
            _ => self.function_of(names).is_some_and(|own| {
                let steps = index.functions[own].item.steps.iter();
                steps.into_iter().any(|step| matches!(step, Step::Text(..)))
            }),
        };
        if with_text {
            Origin::Fixed
        } else {
            Origin::Open
        }
    }
}

/// True for a parameter that can hold the text of a query.
pub(super) fn is_text(ty: &TypeText) -> bool {
    match ty {
        TypeText::Path(names, args) => {
            let last = names.last().map(String::as_str).unwrap_or_default();
            [
                "str",
                "String",
                "AsRef",
                "Into",
                "ToString",
                "SqlSafeStr",
                "IntoStatement",
            ]
            .contains(&last)
                || (last == "Cow" && args.last().is_some_and(is_text))
        }
        _ => false,
    }
}
