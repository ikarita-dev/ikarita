//! The outline of one Rust file for the path of a request (33d, "Which
//! code the reader follows"): its functions with their calls, the fields
//! of its types, its constants with a text and its SQL texts. The parse
//! child makes it from the syntax tree, so the reader keeps no tree. Its
//! JSON has short keys and no empty field: the reader reads one outline
//! for each file.

use serde::{Deserialize, Serialize};

mod around;
mod body;
mod expr;
mod flow;
mod items;
mod macros;
mod other_routes;
mod text;

pub(crate) use items::outline;
pub(crate) use text::{Text, TextPart};

/// The most steps of the functions of one file. The largest real file of
/// a followed crate that was measured has less than a tenth of them.
pub(crate) const STEPS: usize = 100_000;

/// A path as the code writes it. A path that starts with `::` has an empty
/// first name.
pub(crate) type Names = Vec<String>;

/// The number of a step in its function.
pub(crate) type At = u32;

/// A type as the code writes it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum TypeText {
    /// A type that the outline does not follow.
    #[default]
    #[serde(rename = "u")]
    Unknown,
    /// A path with its type arguments.
    #[serde(rename = "p")]
    Path(Names, Vec<TypeText>),
    #[serde(rename = "t")]
    Tuple(Vec<TypeText>),
}

fn is_unknown(own: &TypeText) -> bool {
    *own == TypeText::Unknown
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(own: &bool) -> bool {
    !*own
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(own: &u32) -> bool {
    *own == 0
}

/// What one file gives.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Outline {
    #[serde(rename = "f", default, skip_serializing_if = "Vec::is_empty")]
    pub functions: Vec<Function>,
    #[serde(rename = "t", default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<TypeItem>,
    #[serde(rename = "i", default, skip_serializing_if = "Vec::is_empty")]
    pub traits: Vec<TraitOf>,
    #[serde(rename = "s", default, skip_serializing_if = "Vec::is_empty")]
    pub inside: Vec<TypeInside>,
    #[serde(rename = "c", default, skip_serializing_if = "Vec::is_empty")]
    pub constants: Vec<Constant>,
    #[serde(rename = "m", default, skip_serializing_if = "Vec::is_empty")]
    pub macros: Vec<MacroItem>,
    /// True when the file has more steps than `STEPS`.
    #[serde(rename = "o", default, skip_serializing_if = "is_false")]
    pub over: bool,
}

/// One function or method.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Function {
    /// The modules written inside the file around it.
    #[serde(rename = "m", default, skip_serializing_if = "Vec::is_empty")]
    pub module: Names,
    /// The type of the `impl` block around it.
    #[serde(rename = "o", default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<TypeText>,
    /// The trait of the `impl` block or of the trait item around it.
    #[serde(rename = "t", default, skip_serializing_if = "Option::is_none")]
    pub of_trait: Option<Names>,
    /// The name; `closure at line N` for a closure that answers a route.
    #[serde(rename = "n")]
    pub name: String,
    #[serde(rename = "c", default, skip_serializing_if = "is_false")]
    pub closure: bool,
    #[serde(rename = "r", default, skip_serializing_if = "is_unknown")]
    pub result: TypeText,
    /// The types of its parameters without `self`, as steps.
    #[serde(rename = "p", default, skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<Option<At>>,
    #[serde(rename = "s", default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<Step>,
    /// The steps whose value the function gives.
    #[serde(rename = "g", default, skip_serializing_if = "Vec::is_empty")]
    pub gives: Vec<At>,
    /// The steps in the branches of `if T::HAS_TEST { … }`: from one step
    /// to another one.
    #[serde(rename = "w", default, skip_serializing_if = "Vec::is_empty")]
    pub switched: Vec<(usize, usize)>,
    /// False for a function of a trait with no body.
    #[serde(rename = "b", default, skip_serializing_if = "is_false")]
    pub has_body: bool,
    /// Its first and its last line, for the place of what it does (35a).
    #[serde(rename = "l", default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<(u32, u32)>,
}

/// One step of a function. Its value is what the later steps name by its
/// number.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Step {
    /// A value of this written type.
    #[serde(rename = "t")]
    Typed(TypeText),
    /// A path that is not a variable: a function, a constant or a type.
    #[serde(rename = "p")]
    Path(Names),
    /// A call, with the callee, the arguments and its line.
    #[serde(rename = "c")]
    Call(At, Vec<Option<At>>, u32),
    /// A method call.
    #[serde(rename = "m")]
    Method(MethodCall),
    /// A field, or the place of a tuple.
    #[serde(rename = "f")]
    Field(At, String),
    /// A struct expression.
    #[serde(rename = "k")]
    Make(Names),
    #[serde(rename = "u")]
    Tuple(Vec<Option<At>>),
    /// One of these values: the arms of a `match`.
    #[serde(rename = "e")]
    Either(Vec<At>),
    /// A text: SQL, or the path of a route.
    #[serde(rename = "x")]
    Text(Text, u32),
    /// A file whose text the code holds: `include_str!`, or `query_file!`
    /// with `true`, whose path starts at the folder of the crate.
    #[serde(rename = "i")]
    File(String, bool, u32),
    /// A call of a macro that the outline does not know.
    #[serde(rename = "a")]
    Macro(Names),
    /// A closure of the outline that answers a route: its number.
    #[serde(rename = "l")]
    Closure(usize),
    /// The line of a route call that the reader does not know.
    #[serde(rename = "o")]
    OtherRoute(u32),
}

impl Step {
    /// The line of a step that keeps it.
    pub(crate) fn line(&self) -> Option<u32> {
        match self {
            Step::Text(_, line) | Step::File(_, _, line) => Some(*line),
            _ => None,
        }
    }
}

/// A method call. Only the calls that make a route and the ones with
/// an argument have their line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct MethodCall {
    #[serde(rename = "o", default, skip_serializing_if = "Option::is_none")]
    pub on: Option<At>,
    #[serde(rename = "n")]
    pub name: String,
    #[serde(rename = "a", default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<Option<At>>,
    #[serde(rename = "l", default, skip_serializing_if = "is_zero")]
    pub line: u32,
}

/// One struct, enum, alias or trait.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct TypeItem {
    pub module: Names,
    pub name: String,
    pub kind: TypeKind,
    /// The path of its template file.
    pub template: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) enum TypeKind {
    /// The fields; a tuple struct has the names `0`, `1` and so on.
    Fields(Vec<(String, TypeText)>),
    Alias(TypeText),
    Trait,
}

/// An `impl` block of a trait for a type.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct TraitOf {
    pub module: Names,
    pub owner: TypeText,
    pub of_trait: Names,
}

/// A type inside a trait or an `impl` block: `type Dialect: Dialect;` has
/// its first trait, `type Dialect = Ordinal;` its type.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct TypeInside {
    pub module: Names,
    pub owner: TypeText,
    pub name: String,
    pub ty: TypeText,
}

/// A constant with a text.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Constant {
    pub module: Names,
    /// The type of the `impl` block around it.
    pub owner: Option<TypeText>,
    pub name: String,
    pub text: Text,
    pub line: u32,
}

/// A `macro_rules!` item: its SQL texts and the paths that it calls.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct MacroItem {
    pub module: Names,
    pub name: String,
    pub texts: Vec<(Text, u32)>,
    pub calls: Vec<Names>,
}
