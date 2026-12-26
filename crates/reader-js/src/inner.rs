//! What is inside one statement at the top of a file: the functions that an object holds by name, and the calls that can start a sign-in. The way of one address needs them: who uses `users.find` does not run `users.remove` (35c).

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use crate::blocks::{Shape, walk};
use crate::loads::Load;
use crate::parse::{fixed_text, line_of, text};

/// A function that an object of the statement holds: `sendMagicLink: async
/// () => {…}`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Inner {
    pub name: String,
    /// True when `name` is a key of the object that the statement declares.
    pub direct: bool,
    /// As in a `Block`.
    pub uses: Vec<String>,
    pub loads: Vec<Load>,
    pub first: u32,
    pub last: u32,
}

/// `auth.api.signInMagicLink(…)`, `signIn("email")`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Start {
    /// The names of the call, the first one is a name of the file.
    pub names: Vec<String>,
    /// The first argument, when it is a fixed text: a provider.
    pub first: Option<String>,
    pub line: u32,
}

const FUNCTIONS: [&str; 3] = ["arrow_function", "function_expression", "function"];

fn last_line(node: Node<'_>) -> u32 {
    u32::try_from(node.end_position().row).map_or(u32::MAX, |row| row.saturating_add(1))
}

/// The name of a node that is a function with a key.
fn key<'s>(node: Node<'_>, source: &'s str) -> Option<&'s str> {
    let name = match node.kind() {
        "pair" => {
            let value = node.child_by_field_name("value")?;
            let is_function = FUNCTIONS.contains(&value.kind());
            node.child_by_field_name("key").filter(|_| is_function)?
        }
        "method_definition" => node.child_by_field_name("name")?,
        _ => return None,
    };
    Some(text(name, source).trim_matches(['"', '\'']))
}

/// The value that a statement declares, without `as const`, `satisfies` and
/// a `!`.
fn value(statement: Node<'_>) -> Option<Node<'_>> {
    let own = statement
        .child_by_field_name("declaration")
        .or_else(|| statement.child_by_field_name("value"))
        .unwrap_or(statement);
    let mut value = match own.kind() {
        "lexical_declaration" | "variable_declaration" => {
            own.named_child(0)?.child_by_field_name("value")?
        }
        _ => own,
    };
    while matches!(
        value.kind(),
        "as_expression"
            | "satisfies_expression"
            | "non_null_expression"
            | "parenthesized_expression"
    ) {
        value = value.named_child(0)?;
    }
    Some(value)
}

/// What a statement declares.
pub(crate) fn shape(statement: Node<'_>) -> Shape {
    let own = statement
        .child_by_field_name("declaration")
        .unwrap_or(statement);
    match own.kind() {
        "class_declaration" | "abstract_class_declaration" => {
            let mut cursor = own.walk();
            let body = own.child_by_field_name("body");
            let methods = body.map_or(0, |body| {
                let all = body.named_children(&mut cursor);
                all.filter(|own| own.kind() == "method_definition").count()
            });
            if methods > 1 {
                return Shape::Class;
            }
            Shape::Function
        }
        "function_declaration" | "generator_function_declaration" => Shape::Function,
        _ => match value(statement) {
            Some(value) if FUNCTIONS.contains(&value.kind()) => Shape::Function,
            _ => Shape::Value,
        },
    }
}

/// The names that a function uses and the modules that it loads.
type Used = (Vec<String>, Vec<Load>);

/// The functions that the objects of a statement hold. In a function, only
/// for a statement that sets up the sign-in: its options can be there.
pub(crate) fn inner(
    statement: Node<'_>,
    source: &str,
    is_set_up: bool,
    uses: &dyn Fn(Node<'_>) -> Used,
) -> Vec<Inner> {
    let object = value(statement).filter(|own| own.kind() == "object");
    let mut found = Vec::new();
    let mut cursor = statement.walk();
    let mut is_in = cursor.goto_first_child();
    while is_in {
        let node = cursor.node();
        let name = key(node, source);
        let in_class = node.parent().is_some_and(|own| own.kind() == "class_body");
        if let Some(name) = name.filter(|_| !in_class) {
            let (uses, loads) = uses(node);
            found.push(Inner {
                name: name.to_owned(),
                direct: node.parent() == object,
                uses,
                loads,
                first: line_of(node),
                last: last_line(node),
            });
        }
        let is_closed = name.is_some() || (!is_set_up && FUNCTIONS.contains(&node.kind()));
        if !is_closed && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() || cursor.node() == statement {
                is_in = false;
                break;
            }
        }
    }
    found
}

/// The names of `a.b.c`, only when each one is a name.
fn names(node: Node<'_>, source: &str) -> Option<Vec<String>> {
    match node.kind() {
        "identifier" => Some(vec![text(node, source).to_owned()]),
        "member_expression" => {
            let mut own = names(node.child_by_field_name("object")?, source)?;
            own.push(text(node.child_by_field_name("property")?, source).to_owned());
            Some(own)
        }
        _ => None,
    }
}

/// The library that a call sets up, and true when the call gives it a fixed
/// address: `new OpenAI({ baseURL: "https://other.example" })`.
pub(crate) fn base<'s>(node: Node<'_>, source: &'s str) -> Option<(&'s str, bool)> {
    let field = match node.kind() {
        "new_expression" => "constructor",
        "call_expression" => "function",
        _ => return None,
    };
    let name = node.child_by_field_name(field)?;
    let name = Some(name).filter(|own| own.kind() == "identifier")?;
    let first = node.child_by_field_name("arguments")?.named_child(0);
    let is_fixed = first.is_some_and(|own| {
        let mut cursor = own.walk();
        let mut all = own.named_children(&mut cursor);
        all.any(|own| {
            let key = own.child_by_field_name("key");
            let value = own.child_by_field_name("value");
            key.is_some_and(|own| text(own, source) == "baseURL")
                && value.is_some_and(|own| fixed_text(own, source).is_some())
        })
    });
    Some((text(name, source), is_fixed))
}

/// The calls of a statement that can start a sign-in or a sign-up: the
/// library decides it with the name, and the reader with what the first name
/// is.
pub(crate) fn starts(statement: Node<'_>, source: &str) -> Vec<Start> {
    let mut found = Vec::new();
    walk(statement, &mut |node| {
        if node.kind() != "call_expression" {
            return;
        }
        let function = node.child_by_field_name("function");
        let Some(names) = function.and_then(|own| names(own, source)) else {
            return;
        };
        if names.iter().any(|own| crate::sign_in::can_start(own)) {
            let arguments = node.child_by_field_name("arguments");
            let first = arguments.and_then(|own| own.named_child(0));
            found.push(Start {
                names,
                first: first.and_then(|own| fixed_text(own, source)),
                line: line_of(node),
            });
        }
    });
    found
}
