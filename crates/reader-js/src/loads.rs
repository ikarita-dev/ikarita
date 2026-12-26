//! The modules that the code loads by a call, `await import("./x")`, and the names that it takes from them.

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use crate::parse::{fixed_text, text};

/// One `import("./x")` or `require("./x")`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct Load {
    pub module: String,
    /// The names that the code takes; none when it does not name them.
    pub names: Vec<String>,
}

/// The module that a call loads.
pub(crate) fn load(node: Node<'_>, source: &str) -> Option<Load> {
    if node.kind() != "call_expression" {
        return None;
    }
    let function = node.child_by_field_name("function")?;
    let is_load = function.kind() == "import" || text(function, source) == "require";
    let first = node.child_by_field_name("arguments")?.named_child(0)?;
    let module = fixed_text(first, source).filter(|_| is_load)?;
    let names = names(node, source).unwrap_or_default();
    Some(Load { module, names })
}

/// `const { send } = await import(…)`, `(await import(…)).send` and
/// `import(…).then((own) => own.send)`. None for another use.
fn names(call: Node<'_>, source: &str) -> Option<Vec<String>> {
    let mut own = call;
    let mut up = own.parent()?;
    while matches!(up.kind(), "await_expression" | "parenthesized_expression") {
        own = up;
        up = own.parent()?;
    }
    match up.kind() {
        "variable_declarator" => taken(up.child_by_field_name("name")?, source),
        "member_expression" => {
            let member = text(up.child_by_field_name("property")?, source);
            if own != call || member != "then" {
                return Some(vec![member.to_owned()]);
            }
            let then = up.parent()?.child_by_field_name("arguments")?;
            let function = then.named_child(0)?;
            let one = function.child_by_field_name("parameter");
            let given = one.or_else(|| {
                let all = function.child_by_field_name("parameters")?;
                let first = all.named_child(0)?;
                Some(first.child_by_field_name("pattern").unwrap_or(first))
            })?;
            if given.kind() == "object_pattern" {
                return taken(given, source);
            }
            // Each use of the module must name what it takes.
            let given = text(given, source);
            let mut found = Vec::new();
            let mut is_open = false;
            crate::blocks::walk(function.child_by_field_name("body")?, &mut |node| {
                if node.kind() == "identifier" && text(node, source) == given {
                    match crate::blocks::member(node, source) {
                        Some(own) => found.push(own.to_owned()),
                        None => is_open = true,
                    }
                }
            });
            (!is_open).then_some(found)
        }
        _ => None,
    }
}

/// The names of `{ send, close: end }`; none for a pattern with a rest.
fn taken(pattern: Node<'_>, source: &str) -> Option<Vec<String>> {
    if pattern.kind() != "object_pattern" {
        return None;
    }
    let mut cursor = pattern.walk();
    let all = pattern.named_children(&mut cursor);
    all.filter(|own| own.kind() != "comment")
        .map(|own| {
            let name = match own.kind() {
                "shorthand_property_identifier_pattern" => own,
                "pair_pattern" => own.child_by_field_name("key")?,
                "object_assignment_pattern" => own.child_by_field_name("left")?,
                _ => return None,
            };
            Some(text(name, source).to_owned())
        })
        .collect()
}
