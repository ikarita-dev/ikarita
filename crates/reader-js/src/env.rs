//! The environment variables that a file reads with a fixed name (21a,
//! "VariableFact"): the name, never its value. The walk of `parse` gives
//! each node to `node`; the forms are those of the table of 21a.

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use crate::parse::{JsFile, fixed_text, line_of, text};

/// One read of a variable: its name as the code writes it, and its line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Variable {
    pub name: String,
    pub line: u32,
}

/// The object of the variables in a node.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Object {
    /// `process.env`, `import.meta.env`, `Bun.env`: each name counts.
    Proven,
    /// `env`, `<x>.env`: by convention, so only a name in capitals counts.
    Convention,
}

/// The object of the variables that a node is, if any.
fn object(node: Node<'_>, source: &str) -> Option<Object> {
    match node.kind() {
        "identifier" if text(node, source) == "env" => Some(Object::Convention),
        "member_expression" => {
            let property = node.child_by_field_name("property")?;
            if text(property, source) != "env" {
                return None;
            }
            let owner = node.child_by_field_name("object")?;
            let proven =
                owner.kind() == "meta_property" || matches!(text(owner, source), "process" | "Bun");
            Some(if proven {
                Object::Proven
            } else {
                Object::Convention
            })
        }
        _ => None,
    }
}

/// True for an object of the variables.
pub(crate) fn is_object(node: Node<'_>, source: &str) -> bool {
    object(node, source).is_some()
}

/// True when a name counts for the object.
fn counts(object: Object, name: &str) -> bool {
    object == Object::Proven
        || (name.starts_with(|c: char| c.is_ascii_uppercase())
            && name
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
}

fn push(file: &mut JsFile, name: &str, line: u32) {
    file.variables.push(Variable {
        name: name.to_owned(),
        line,
    });
}

/// The variables of one node of the walk.
pub(crate) fn node(node: Node<'_>, source: &str, file: &mut JsFile) {
    let field = |name| node.child_by_field_name(name);
    match node.kind() {
        "member_expression" => {
            if let (Some(owner), Some(property)) = (field("object"), field("property"))
                && let Some(object) = object(owner, source)
                && property.kind() == "property_identifier"
                && counts(object, text(property, source))
            {
                push(file, text(property, source), line_of(node));
            }
        }
        "subscript_expression" => {
            if let (Some(owner), Some(index)) = (field("object"), field("index"))
                && object(owner, source) == Some(Object::Proven)
            {
                match fixed_text(index, source) {
                    Some(name) => push(file, &name, line_of(node)),
                    None => {
                        file.env_dynamic.get_or_insert(line_of(node));
                    }
                }
            }
        }
        "call_expression" => deno_get(node, source, file),
        "variable_declarator" => {
            if let (Some(pattern), Some(value)) = (field("name"), field("value"))
                && pattern.kind() == "object_pattern"
                && let Some(object) = object(value, source)
            {
                let mut cursor = pattern.walk();
                for item in pattern.named_children(&mut cursor) {
                    let key = match item.kind() {
                        "shorthand_property_identifier_pattern" => Some(item),
                        "pair_pattern" => item.child_by_field_name("key"),
                        _ => None,
                    };
                    if let Some(key) = key.filter(|k| counts(object, text(*k, source))) {
                        push(file, text(key, source), line_of(key));
                    }
                }
            }
        }
        _ => {}
    }
}

/// The name of a variable that a node reads with a fixed name, if any:
/// the head of an argument of a request call (22a, the Wrangler
/// variables).
pub(crate) fn read_name(node: Node<'_>, source: &str) -> Option<String> {
    let field = |name| node.child_by_field_name(name);
    match node.kind() {
        "member_expression" => {
            let (owner, property) = (field("object")?, field("property")?);
            let object = object(owner, source)?;
            (property.kind() == "property_identifier" && counts(object, text(property, source)))
                .then(|| text(property, source).to_owned())
        }
        "subscript_expression" => {
            (object(field("object")?, source)? == Object::Proven).then_some(())?;
            fixed_text(field("index")?, source)
        }
        _ => None,
    }
}

/// `Deno.env.get("NAME")`.
fn deno_get(node: Node<'_>, source: &str, file: &mut JsFile) {
    let Some(function) = node.child_by_field_name("function") else {
        return;
    };
    if function.kind() != "member_expression"
        || function
            .child_by_field_name("object")
            .is_none_or(|owner| text(owner, source) != "Deno.env")
        || function
            .child_by_field_name("property")
            .is_none_or(|property| text(property, source) != "get")
    {
        return;
    }
    let first = node
        .child_by_field_name("arguments")
        .and_then(|arguments| arguments.named_child(0));
    match first.and_then(|arg| fixed_text(arg, source)) {
        Some(name) => push(file, &name, line_of(node)),
        None => {
            file.env_dynamic.get_or_insert(line_of(node));
        }
    }
}

#[cfg(test)]
mod tests;
