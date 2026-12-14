//! The receiver rule (05c, "The receiver rule"): the names of a Go package
//! that hold a mux or a router, known by the text only, from a set of
//! types and a set of constructors. The names are collected for the whole
//! unit.

use std::collections::HashSet;

use tree_sitter::Node;

use super::GoUnit;
use super::node::{field_children, is_qualified, items, nodes, text, unparen};

/// The types and the constructors of one pattern.
pub(crate) struct Rule {
    /// True for an import path of the library of the types.
    pub library: fn(&str) -> bool,
    /// The names of the types, for example `ServeMux`.
    pub types: &'static [&'static str],
    /// The names of the constructors, for example `NewServeMux`.
    pub constructors: &'static [&'static str],
}

/// The known names of a unit.
pub(crate) struct Known {
    pub names: HashSet<String>,
}

/// True when the node is a type of the set, or a pointer to it.
fn is_set_type(node: Node<'_>, source: &str, local: &[String], rule: &Rule) -> bool {
    let node = if node.kind() == "pointer_type" {
        match node.named_child(0) {
            Some(inner) => inner,
            None => return false,
        }
    } else {
        node
    };
    is_qualified(node, source, local, rule.types)
}

/// The first result type of a function declaration.
fn first_result(function: Node<'_>) -> Option<Node<'_>> {
    let result = function.child_by_field_name("result")?;
    if result.kind() != "parameter_list" {
        return Some(result);
    }
    items(result)
        .into_iter()
        .find(|item| item.kind() == "parameter_declaration")?
        .child_by_field_name("type")
}

impl Known {
    pub(crate) fn of(unit: &GoUnit, rule: &Rule) -> Self {
        // The functions of the unit whose first result is a type of the set.
        let mut functions: HashSet<String> = HashSet::new();
        for file in &unit.files {
            let Some(syntax) = file.syntax() else {
                continue;
            };
            let source = syntax.source.as_str();
            let local = syntax.names(rule.library);
            for node in items(syntax.tree.root_node()) {
                if node.kind() != "function_declaration" {
                    continue;
                }
                let result = first_result(node);
                if let (Some(name), Some(result)) = (node.child_by_field_name("name"), result)
                    && is_set_type(result, source, &local, rule)
                {
                    functions.insert(text(name, source).to_owned());
                }
            }
        }
        let mut names = HashSet::new();
        for file in &unit.files {
            let Some(syntax) = file.syntax() else {
                continue;
            };
            let source = syntax.source.as_str();
            let local = syntax.names(rule.library);
            let is_value = |value: Node<'_>| is_set_value(value, source, &local, rule, &functions);
            for node in nodes(syntax.tree.root_node()) {
                match node.kind() {
                    "parameter_declaration" | "field_declaration" | "var_spec" => {
                        let typed = node
                            .child_by_field_name("type")
                            .is_some_and(|ty| is_set_type(ty, source, &local, rule));
                        let declared = field_children(node, "name");
                        if typed {
                            names
                                .extend(declared.iter().map(|name| text(*name, source).to_owned()));
                        }
                        if let Some(values) = node.child_by_field_name("value") {
                            for (name, value) in declared.iter().zip(items(values)) {
                                if is_value(value) {
                                    names.insert(text(*name, source).to_owned());
                                }
                            }
                        }
                    }
                    "short_var_declaration" | "assignment_statement" => {
                        let operator = node
                            .child_by_field_name("operator")
                            .map_or("", |operator| text(operator, source));
                        if node.kind() == "assignment_statement" && operator != "=" {
                            continue;
                        }
                        let (Some(left), Some(right)) = (
                            node.child_by_field_name("left"),
                            node.child_by_field_name("right"),
                        ) else {
                            continue;
                        };
                        for (target, value) in items(left).into_iter().zip(items(right)) {
                            if is_value(value)
                                && let Some(name) = assigned_name(target, source)
                            {
                                names.insert(name.to_owned());
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        Known { names }
    }

    /// True when the receiver is a known name, or a selector whose last
    /// field is one. Each pattern adds its own known values.
    pub(crate) fn is_known(&self, node: Node<'_>, source: &str) -> bool {
        let node = unparen(node);
        match node.kind() {
            "identifier" => self.names.contains(text(node, source)),
            "selector_expression" => node
                .child_by_field_name("field")
                .is_some_and(|field| self.names.contains(text(field, source))),
            _ => false,
        }
    }
}

/// The name on the left side: an identifier, or the last field of a
/// selector.
fn assigned_name<'s>(target: Node<'_>, source: &'s str) -> Option<&'s str> {
    match target.kind() {
        "identifier" => Some(text(target, source)),
        "selector_expression" => target
            .child_by_field_name("field")
            .map(|field| text(field, source)),
        _ => None,
    }
}

/// True when the value is a call of a constructor, `&T{…}`, `new(T)`, or a
/// call of a function of the unit whose first result is a type of the set.
fn is_set_value(
    value: Node<'_>,
    source: &str,
    local: &[String],
    rule: &Rule,
    functions: &HashSet<String>,
) -> bool {
    let value = unparen(value);
    match value.kind() {
        "call_expression" => {
            let Some(function) = value.child_by_field_name("function").map(unparen) else {
                return false;
            };
            if is_qualified(function, source, local, rule.constructors) {
                return true;
            }
            if function.kind() != "identifier" {
                return false;
            }
            let name = text(function, source);
            if name == "new" {
                let arguments = value
                    .child_by_field_name("arguments")
                    .map(items)
                    .unwrap_or_default();
                return matches!(arguments.as_slice(), [only] if is_qualified(*only, source, local, rule.types));
            }
            functions.contains(name)
        }
        "unary_expression" => {
            let operator = value
                .child_by_field_name("operator")
                .map_or("", |operator| text(operator, source));
            let literal = value.child_by_field_name("operand").map(unparen);
            operator == "&"
                && literal.is_some_and(|literal| {
                    literal.kind() == "composite_literal"
                        && literal
                            .child_by_field_name("type")
                            .is_some_and(|ty| is_qualified(ty, source, local, rule.types))
                })
        }
        _ => false,
    }
}
