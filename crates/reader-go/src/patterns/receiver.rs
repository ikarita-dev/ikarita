//! The receiver rule (05c, "The receiver rule"): the names of a Go package
//! that hold a mux or a router, known by the text only, from a set of
//! types and a set of constructors. The names are collected for the whole
//! unit: a summary of each file, then one resolution.

use std::collections::HashSet;

use tree_sitter::Node;

use crate::parse::Syntax;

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
#[derive(Default)]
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

/// What the receiver rule takes from the files of a unit, one file at a
/// time (05a, "The memory of the reader"): the functions whose first
/// result is a type of the set, the names that are known in the file
/// alone, and each name that a call of a plain function gives. A call is
/// resolved when every file is read.
#[derive(Default)]
pub(crate) struct Summary {
    functions: HashSet<String>,
    names: HashSet<String>,
    /// The name, and the function whose call gives its value.
    calls: HashSet<(String, String)>,
}

/// What a value is for the rule.
enum Value<'s> {
    Set,
    /// A call of the function with this name: a value of the set when the
    /// first result of the function is a type of the set.
    Call(&'s str),
    Other,
}

impl Summary {
    /// Takes the facts of one file.
    pub(crate) fn file(&mut self, syntax: &Syntax, rule: &Rule) {
        let source = syntax.source.as_str();
        let local = syntax.names(rule.library);
        let root = syntax.tree.root_node();
        for node in items(root) {
            if node.kind() != "function_declaration" {
                continue;
            }
            let result = first_result(node);
            if let (Some(name), Some(result)) = (node.child_by_field_name("name"), result)
                && is_set_type(result, source, &local, rule)
            {
                self.functions.insert(text(name, source).to_owned());
            }
        }
        let mut add = |name: &str, value: Value<'_>| match value {
            Value::Set => {
                self.names.insert(name.to_owned());
            }
            Value::Call(function) => {
                self.calls.insert((name.to_owned(), function.to_owned()));
            }
            Value::Other => {}
        };
        for node in nodes(root) {
            match node.kind() {
                "parameter_declaration" | "field_declaration" | "var_spec" => {
                    let typed = node
                        .child_by_field_name("type")
                        .is_some_and(|ty| is_set_type(ty, source, &local, rule));
                    let declared = field_children(node, "name");
                    if typed {
                        for name in &declared {
                            add(text(*name, source), Value::Set);
                        }
                    }
                    if let Some(values) = node.child_by_field_name("value") {
                        for (name, value) in declared.iter().zip(items(values)) {
                            add(text(*name, source), set_value(value, source, &local, rule));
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
                        if let Some(name) = assigned_name(target, source) {
                            add(name, set_value(value, source, &local, rule));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// The known names of the unit, after its last file.
    pub(crate) fn known(self) -> Known {
        let Summary {
            functions,
            mut names,
            calls,
        } = self;
        for (name, function) in calls {
            if functions.contains(&function) {
                names.insert(name);
            }
        }
        Known { names }
    }
}

impl Known {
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

/// What the value is: a call of a constructor, `&T{…}` or `new(T)` is a
/// value of the set; a call of a plain function is one when the first
/// result of the function is a type of the set.
fn set_value<'s>(value: Node<'_>, source: &'s str, local: &[String], rule: &Rule) -> Value<'s> {
    let value = unparen(value);
    let set = |yes: bool| if yes { Value::Set } else { Value::Other };
    match value.kind() {
        "call_expression" => {
            let Some(function) = value.child_by_field_name("function").map(unparen) else {
                return Value::Other;
            };
            if is_qualified(function, source, local, rule.constructors) {
                return Value::Set;
            }
            if function.kind() != "identifier" {
                return Value::Other;
            }
            let name = text(function, source);
            if name == "new" {
                let arguments = value
                    .child_by_field_name("arguments")
                    .map(items)
                    .unwrap_or_default();
                return set(
                    matches!(arguments.as_slice(), [only] if is_qualified(*only, source, local, rule.types)),
                );
            }
            Value::Call(name)
        }
        "unary_expression" => {
            let operator = value
                .child_by_field_name("operator")
                .map_or("", |operator| text(operator, source));
            let literal = value.child_by_field_name("operand").map(unparen);
            set(operator == "&"
                && literal.is_some_and(|literal| {
                    literal.kind() == "composite_literal"
                        && literal
                            .child_by_field_name("type")
                            .is_some_and(|ty| is_qualified(ty, source, local, rule.types))
                }))
        }
        _ => Value::Other,
    }
}
