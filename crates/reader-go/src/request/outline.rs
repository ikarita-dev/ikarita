//! The outline of one Go file for the path of a request (33e, "How the
//! reader works"): its functions with their calls, the fields of its
//! types, its package variables and its texts. The parse child makes it
//! from the syntax tree, so the reader keeps no tree. Its JSON has short
//! keys and no empty field: the reader reads one outline for each file.

use serde::{Deserialize, Serialize};

mod body;
mod calls;
mod declared;
mod expr;
mod file;
mod types;

pub(crate) use file::outline;

/// The most steps of the functions of one file. The largest file of the
/// apps that were measured has less than a tenth of them.
pub(crate) const STEPS: usize = 100_000;

/// The number of a step in its function.
pub(crate) type At = u32;

/// A type as the code writes it, with no pointer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum TypeText {
    /// A type that the outline does not follow.
    #[default]
    #[serde(rename = "u")]
    Unknown,
    /// `Shelf`, a type of the package.
    #[serde(rename = "o")]
    Own(String),
    /// `stock.Shelf`, with the name of the import.
    #[serde(rename = "p")]
    Of(String, String),
    /// The elements of a slice, an array, a map or a channel.
    #[serde(rename = "l")]
    List(Box<TypeText>),
    /// A function, with its results.
    #[serde(rename = "f")]
    Function(Vec<TypeText>),
}

/// What one file gives.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Outline {
    /// The functions and the methods. The first one has the values of the
    /// package variables and has no name.
    #[serde(rename = "f", default, skip_serializing_if = "Vec::is_empty")]
    pub functions: Vec<Function>,
    #[serde(rename = "t", default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<TypeItem>,
    /// The variables and the constants of the package, with the step of
    /// the first function that makes the value.
    #[serde(rename = "g", default, skip_serializing_if = "Vec::is_empty")]
    pub globals: Vec<(String, At)>,
    /// True when the file has more steps than `STEPS`, or code that is too
    /// deep.
    #[serde(rename = "o", default, skip_serializing_if = "is_false")]
    pub over: bool,
}

/// One function or method.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Function {
    #[serde(rename = "n", default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The type of a method.
    #[serde(rename = "o", default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    #[serde(rename = "r", default, skip_serializing_if = "Vec::is_empty")]
    pub results: Vec<TypeText>,
    /// The types of the parameters.
    #[serde(rename = "p", default, skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<TypeText>,
    #[serde(rename = "s", default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<Step>,
    /// The steps whose value is the first result.
    #[serde(rename = "g", default, skip_serializing_if = "Vec::is_empty")]
    pub gives: Vec<At>,
    #[serde(rename = "c", default, skip_serializing_if = "Vec::is_empty")]
    pub closures: Vec<Closure>,
}

/// A function literal: its steps are steps of the function around it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Closure {
    /// The first step and the step after the last one.
    #[serde(rename = "f")]
    pub from: At,
    #[serde(rename = "t")]
    pub to: At,
    #[serde(rename = "p", default, skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<TypeText>,
    #[serde(rename = "r", default, skip_serializing_if = "Vec::is_empty")]
    pub results: Vec<TypeText>,
    #[serde(rename = "g", default, skip_serializing_if = "Vec::is_empty")]
    pub gives: Vec<At>,
    #[serde(rename = "l")]
    pub line: u32,
}

/// One step of a function. Its value is what the other steps name by its
/// number.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Step {
    /// A value of this written type.
    #[serde(rename = "t")]
    Typed(TypeText),
    /// A parameter of the function, or of the closure with this number.
    #[serde(rename = "a")]
    Parameter(Option<u32>, u32, TypeText),
    /// A variable: each value that the code gives it.
    #[serde(rename = "v")]
    Variable(Vec<At>),
    /// A name that is no variable of the function: of the package, of an
    /// import or of Go.
    #[serde(rename = "n")]
    Name(String),
    /// `x.F`: a field, a method, or an item of an imported package.
    #[serde(rename = "s")]
    Select(At, String),
    #[serde(rename = "c")]
    Call(Call),
    /// `T{F: x, y}`, with the names of the fields.
    #[serde(rename = "k")]
    Make(TypeText, Vec<(String, At)>),
    /// An element of a list: `x[i]`, or the value of `range`.
    #[serde(rename = "e")]
    Element(At, Option<At>),
    /// A result of a call with more than one.
    #[serde(rename = "r")]
    Result(At, u32),
    /// A fixed text, with its line.
    #[serde(rename = "x")]
    Text(String, u32),
    /// A sum of texts, with its line.
    #[serde(rename = "j")]
    Sum(Vec<Option<At>>, u32),
    #[serde(rename = "l")]
    Closure(u32),
    /// `x.F = y`, or `v = y` for a variable of the package.
    #[serde(rename = "w")]
    Set(At, At),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Call {
    #[serde(rename = "f")]
    pub callee: At,
    #[serde(rename = "a", default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<Option<At>>,
    /// The line of the first argument.
    #[serde(rename = "l")]
    pub line: u32,
}

/// One type of the package.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TypeItem {
    #[serde(rename = "n")]
    pub name: String,
    #[serde(rename = "k")]
    pub kind: TypeKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum TypeKind {
    /// The fields; a field with an empty name is embedded.
    #[serde(rename = "s")]
    Struct(Vec<(String, TypeText)>),
    /// The methods, and the embedded interfaces.
    #[serde(rename = "i")]
    Interface(Vec<Asked>, Vec<TypeText>),
    /// `type A B`, and `true` for `type A = B`.
    #[serde(rename = "a")]
    Of(TypeText, bool),
}

/// A method that an interface asks: its name, its parameters and its
/// results.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Asked(pub String, pub Vec<TypeText>, pub Vec<TypeText>);

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(own: &bool) -> bool {
    !*own
}
