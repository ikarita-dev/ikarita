//! The object of each call of a method, so that the path of a request goes to one method of the next class and not to all of them (33b, "Release C").

use std::collections::HashMap;

use tree_sitter::Node;

use super::inside::{Inside, Kind, property, type_of};
use super::members::Seen;
use super::{fixed_text, text};

/// The variables of one method, each with its receiver: a full class name,
/// `$name` for a property of the class, or `()name` for the result of a
/// method of the class.
pub(super) type Vars = HashMap<String, String>;

/// The parentheses and the assignments around an object that count.
const DEPTH: usize = 4;

pub(super) fn take(
    kind: &str,
    node: Node<'_>,
    seen: &Seen<'_, '_>,
    member: usize,
    inside: &mut Inside,
) {
    let field = |name: &str| node.child_by_field_name(name);
    let name = |node: Node<'_>| property(text(node, seen.source));
    match kind {
        "simple_parameter" | "property_promotion_parameter" => {
            let class = field("type").and_then(|node| type_of(node, seen));
            if let (Some(own), Some(class)) = (field("name"), class) {
                inside.vars.insert(name(own), class);
            }
        }
        "assignment_expression" => {
            if let (Some(left), Some(right)) = (field("left"), field("right"))
                && left.kind() == "variable_name"
            {
                match receiver(right, seen, &inside.vars, 0) {
                    Some(object) => inside.vars.insert(name(left), object),
                    None => inside.vars.remove(&name(left)),
                };
            }
        }
        "member_call_expression" | "nullsafe_member_call_expression" | "scoped_call_expression" => {
            let object = field("object").or(field("scope"));
            let object = object.and_then(|node| receiver(node, seen, &inside.vars, 0));
            if let (Some(object), Some(method)) = (object, field("name")) {
                let method = text(method, seen.source).to_ascii_lowercase();
                // `find('open')` of CakePHP runs `findOpen`.
                let first = field("arguments").and_then(|list| list.named_child(0)?.named_child(0));
                if method == "find"
                    && let Some(name) = first.and_then(|value| fixed_text(value, seen.source))
                {
                    let site = format!("{object}>find{}", name.to_ascii_lowercase());
                    inside.add(member, Kind::Call, site);
                }
                inside.add(member, Kind::Call, format!("{object}>{method}"));
            }
        }
        _ => {}
    }
}

fn receiver(node: Node<'_>, seen: &Seen<'_, '_>, vars: &Vars, depth: usize) -> Option<String> {
    let source = seen.source;
    let field = |name: &str| node.child_by_field_name(name);
    let own = || field("object").is_some_and(|object| text(object, source) == "$this");
    let name = || Some(property(text(field("name")?, source)));
    match node.kind() {
        "variable_name" => vars.get(&property(text(node, source))).cloned(),
        "parenthesized_expression" if depth < DEPTH => {
            receiver(node.named_child(0)?, seen, vars, depth + 1)
        }
        "assignment_expression" if depth < DEPTH => {
            receiver(field("right")?, seen, vars, depth + 1)
        }
        "member_access_expression" if own() => Some(format!("${}", name()?)),
        "member_call_expression" if own() => Some(format!("(){}", name()?)),
        "object_creation_expression" => class(node.named_child(0)?, seen),
        "name" | "qualified_name" | "relative_name" => class(node, seen),
        // `app(Orders::class)` of Laravel.
        "function_call_expression" => {
            let function = text(field("function")?, source);
            if !matches!(function.trim_start_matches('\\'), "app" | "resolve") {
                return None;
            }
            let value = field("arguments")?.named_child(0)?.named_child(0)?;
            let word = value.named_child(1).map(|word| text(word, source));
            (value.kind() == "class_constant_access_expression" && word == Some("class"))
                .then(|| class(value.named_child(0)?, seen))?
        }
        _ => None,
    }
}

fn class(node: Node<'_>, seen: &Seen<'_, '_>) -> Option<String> {
    let written = text(node, seen.source);
    let own = ["self", "static", "parent"];
    (node.kind().ends_with("name") && !own.iter().any(|word| written.eq_ignore_ascii_case(word)))
        .then(|| seen.names.class(written))
}
