//! The outline of one Python file for the path of a request (33k): its
//! functions and its classes, each with the names that it binds and the
//! expressions that it runs. The parse child makes it from the syntax tree, so
//! the reader keeps no tree. Its JSON has short keys and no empty field.

use serde::{Deserialize, Serialize};

mod body;
mod expr;
mod file;
mod given;
mod guards;
mod set;

pub(crate) use file::outline;
pub(crate) use guards::{Asks, Guard};

/// The most expressions of the functions of one file.
pub(crate) const MOST: usize = 200_000;

/// What one file gives.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Outline {
    /// The functions, the methods and the functions inside them. The first one
    /// is the code of the file in no function.
    #[serde(rename = "f", default, skip_serializing_if = "Vec::is_empty")]
    pub functions: Vec<Function>,
    #[serde(rename = "c", default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<Class>,
    /// True when the file has more than `MOST` expressions.
    #[serde(rename = "o", default, skip_serializing_if = "is_false")]
    pub over: bool,
}

/// One function.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Function {
    /// The name with the ones around it: `create_app.health`, `Board.read`.
    /// Empty for the code in no function.
    #[serde(rename = "n", default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The line of its name, and its last line.
    #[serde(rename = "l", default)]
    pub line: u32,
    #[serde(rename = "e", default)]
    pub end: u32,
    /// The function around it; the first one for a function of the file.
    #[serde(rename = "a", default)]
    pub around: usize,
    /// The class of a method.
    #[serde(rename = "c", default, skip_serializing_if = "Option::is_none")]
    pub class: Option<usize>,
    #[serde(rename = "p", default, skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<Parameter>,
    #[serde(rename = "t", default, skip_serializing_if = "Option::is_none")]
    pub gives_type: Option<Ex>,
    #[serde(rename = "d", default, skip_serializing_if = "Vec::is_empty")]
    pub decorators: Vec<Ex>,
    #[serde(rename = "b", default, skip_serializing_if = "Vec::is_empty")]
    pub binds: Vec<(String, Bind)>,
    /// The expressions that its code runs, without the ones of the functions
    /// inside it.
    #[serde(rename = "r", default, skip_serializing_if = "Vec::is_empty")]
    pub runs: Vec<Ex>,
    /// The line of the statement of each one.
    #[serde(rename = "q", default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<u32>,
    /// `user.name = value`, with its line.
    #[serde(rename = "s", default, skip_serializing_if = "Vec::is_empty")]
    pub sets: Vec<(Ex, String, u32)>,
    /// The values that it gives back.
    #[serde(rename = "g", default, skip_serializing_if = "Vec::is_empty")]
    pub gives: Vec<Ex>,
    /// The line of each one.
    #[serde(rename = "k", default, skip_serializing_if = "Vec::is_empty")]
    pub given_at: Vec<u32>,
    /// The lines that run only for some requests.
    #[serde(rename = "w", default, skip_serializing_if = "Vec::is_empty")]
    pub guards: Vec<Guard>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Parameter {
    #[serde(rename = "n")]
    pub name: String,
    #[serde(rename = "t", default, skip_serializing_if = "Option::is_none")]
    pub of: Option<Ex>,
    #[serde(rename = "v", default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Ex>,
    /// Its value when that is `True` or `False`.
    #[serde(rename = "b", default, skip_serializing_if = "Option::is_none")]
    pub flag: Option<bool>,
    /// True for `shop=None`.
    #[serde(rename = "o", default, skip_serializing_if = "is_false")]
    pub is_none: bool,
}

/// One class.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Class {
    #[serde(rename = "n")]
    pub name: String,
    #[serde(rename = "l")]
    pub line: u32,
    /// The function around it.
    #[serde(rename = "a", default)]
    pub around: usize,
    #[serde(rename = "b", default, skip_serializing_if = "Vec::is_empty")]
    pub bases: Vec<Ex>,
    /// The methods, and the names of its body.
    #[serde(rename = "f", default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<(String, Bind)>,
    /// `self.x = …`, with the method that has it.
    #[serde(rename = "s", default, skip_serializing_if = "Vec::is_empty")]
    pub sets: Vec<(String, usize, Bind)>,
    /// True for a class of an ORM that is a table: `table=True` or
    /// `__tablename__`.
    #[serde(rename = "m", default, skip_serializing_if = "is_false")]
    pub is_table: bool,
}

/// What gives a name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Bind {
    /// `x = value`, and the type that the code writes.
    #[serde(rename = "v")]
    Value(Option<Ex>, Option<Ex>),
    /// `with value as x`.
    #[serde(rename = "w")]
    With(Ex),
    /// `for x in value`.
    #[serde(rename = "e")]
    Each(Ex),
    #[serde(rename = "f")]
    Function(usize),
    #[serde(rename = "c")]
    Class(usize),
    /// The full name of an import: `shop.db`, `..core.db`.
    #[serde(rename = "i")]
    Import(String),
}

/// One expression. An expression that says nothing for the path of a request
/// is a hole.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Ex {
    #[default]
    #[serde(rename = "u")]
    Hole,
    #[serde(rename = "x")]
    Text(String, u32),
    /// A text from parts, with the line of its start.
    #[serde(rename = "j")]
    Sum(Vec<Ex>, u32),
    /// One of these values: `a if ready else b`, `a or b`.
    #[serde(rename = "o")]
    Either(Vec<Ex>),
    #[serde(rename = "n")]
    Name(String),
    #[serde(rename = "s")]
    Field(Box<Ex>, String),
    #[serde(rename = "c")]
    Call(Box<Call>),
    /// A list, a tuple, a set or the values of a dictionary.
    #[serde(rename = "l")]
    List(Vec<Ex>),
    /// `x[y]`: also a type with its arguments.
    #[serde(rename = "i")]
    Index(Box<Ex>, Vec<Ex>),
    /// Expressions inside one that gives nothing itself: a `lambda`, a
    /// comparison.
    #[serde(rename = "m")]
    Many(Vec<Ex>),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Call {
    #[serde(rename = "f")]
    pub callee: Ex,
    #[serde(rename = "a", default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<Ex>,
    #[serde(rename = "n", default, skip_serializing_if = "Vec::is_empty")]
    pub named: Vec<(String, Ex)>,
    #[serde(rename = "l")]
    pub line: u32,
    /// The arguments with a name that are `True` or `False`.
    #[serde(rename = "b", default, skip_serializing_if = "Vec::is_empty")]
    pub flags: Vec<(String, bool)>,
    /// True for `*args` and `**kwargs`: the code does not say which arguments
    /// the call gives.
    #[serde(rename = "o", default, skip_serializing_if = "std::ops::Not::not")]
    pub is_open: bool,
}

impl Call {
    /// The argument at the place, else the one with the name.
    pub(crate) fn at(&self, place: usize, name: &str) -> Option<&Ex> {
        self.args.get(place).or_else(|| self.of(name))
    }

    pub(crate) fn of(&self, name: &str) -> Option<&Ex> {
        let mut named = self.named.iter();
        named.find(|own| own.0 == name).map(|own| &own.1)
    }
}

impl Ex {
    /// The last name of `a.b.c`.
    pub(crate) fn last(&self) -> &str {
        match self {
            Ex::Name(name) | Ex::Field(_, name) => name,
            _ => "",
        }
    }

    /// The expressions directly in this one.
    pub(crate) fn inner(&self) -> Vec<&Ex> {
        match self {
            Ex::Hole | Ex::Text(..) | Ex::Name(_) => Vec::new(),
            Ex::Sum(all, _) | Ex::Either(all) | Ex::List(all) | Ex::Many(all) => {
                all.iter().collect()
            }
            Ex::Field(on, _) => vec![on],
            Ex::Index(on, all) => [&**on].into_iter().chain(all).collect(),
            Ex::Call(call) => {
                let named = call.named.iter().map(|own| &own.1);
                let all = [&call.callee].into_iter().chain(&call.args);
                all.chain(named).collect()
            }
        }
    }
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(own: &bool) -> bool {
    !*own
}

#[cfg(test)]
mod tests;
