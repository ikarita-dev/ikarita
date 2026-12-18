//! The head of an expression (22a, "The request rule"): its address at
//! the start, through templates, `+`, default values, calls and the
//! bindings of the same file, at most 4 names.

use std::collections::HashSet;

use tree_sitter::Node;

use super::{Collector, FUNCTIONS, Head, NAMES};
use crate::parse::{fixed_text, text};

impl<'t> Collector<'t> {
    /// The value of the binding of a name at a node: first in the
    /// functions that hold the node, the innermost first, then at the top
    /// of the file.
    pub(crate) fn binding(&self, at: Node<'t>, name: &str) -> Option<Node<'t>> {
        let found = self.bindings.get(name)?;
        let mut next = Some(at);
        while let Some(node) = next {
            if FUNCTIONS.contains(&node.kind())
                && let Some((_, value)) = found.iter().find(|(scope, _)| *scope == node.id())
            {
                return Some(*value);
            }
            next = node.parent();
        }
        found
            .iter()
            .find(|(scope, _)| *scope == self.root)
            .map(|(_, value)| *value)
    }

    /// The head of an expression (22a, "The request rule").
    pub(crate) fn head(
        &self,
        node: Node<'t>,
        source: &'t str,
        names: &mut HashSet<&'t str>,
    ) -> Option<Head<'t>> {
        let first = |node: Node<'t>| node.named_child(0);
        match node.kind() {
            "string" => Some(Head {
                start: fixed_text(node, source)?,
                complete: true,
                origin: Some(node),
                variable: None,
            }),
            "template_string" => self.template(node, source, names),
            "binary_expression" => {
                let operator = node
                    .child_by_field_name("operator")
                    .map(|o| text(o, source));
                match operator {
                    Some("+") => {
                        let mut head =
                            self.head(node.child_by_field_name("left")?, source, names)?;
                        head.complete = false;
                        Some(head)
                    }
                    Some("??" | "||") => {
                        self.head(node.child_by_field_name("right")?, source, names)
                    }
                    _ => None,
                }
            }
            "call_expression" => {
                let function = node.child_by_field_name("function")?;
                if function.kind() == "member_expression" {
                    self.head(function.child_by_field_name("object")?, source, names)
                } else {
                    self.head(
                        first(node.child_by_field_name("arguments")?)?,
                        source,
                        names,
                    )
                }
            }
            "new_expression" => self.head(
                first(node.child_by_field_name("arguments")?)?,
                source,
                names,
            ),
            "parenthesized_expression"
            | "await_expression"
            | "non_null_expression"
            | "as_expression"
            | "satisfies_expression"
            | "type_assertion" => self.head(first(node)?, source, names),
            "identifier" => {
                let name = text(node, source);
                if names.len() >= NAMES || !names.insert(name) {
                    return None;
                }
                self.head(self.binding(node, name)?, source, names)
            }
            _ => crate::env::read_name(node, source).map(|name| Head {
                start: String::new(),
                complete: false,
                origin: None,
                variable: Some(name),
            }),
        }
    }

    /// The head of a template: its text before the first substitution, or
    /// the head of a substitution at its start.
    fn template(
        &self,
        node: Node<'t>,
        source: &'t str,
        names: &mut HashSet<&'t str>,
    ) -> Option<Head<'t>> {
        let first = node.named_child(0);
        if let Some(substitution) = first.filter(|child| child.kind() == "template_substitution") {
            let mut head = self.head(substitution.named_child(0)?, source, names)?;
            head.complete = false;
            return Some(head);
        }
        let (start, complete) = literal_start(node, source)?;
        Some(Head {
            start,
            complete,
            origin: Some(node),
            variable: None,
        })
    }
}

/// The fixed start of a string or a template, and whether it is whole.
pub(crate) fn literal_start(node: Node<'_>, source: &str) -> Option<(String, bool)> {
    if node.kind() == "string" {
        return fixed_text(node, source).map(|text| (text, true));
    }
    let mut start = String::new();
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        match child.kind() {
            "string_fragment" => start.push_str(text(child, source)),
            "escape_sequence" => start.push_str(&crate::literal::escape(text(child, source))),
            _ => return Some((start, false)),
        }
    }
    Some((start, true))
}
