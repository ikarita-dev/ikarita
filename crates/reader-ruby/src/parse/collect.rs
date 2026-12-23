//! The second walk of the tree of a Ruby file: its strings, its calls and its bindings, for the addresses (27e) and for the paths that it reads (28a). Only a file whose text can hold one of them is walked again.

use std::collections::HashMap;

use tree_sitter::{Node, Tree};

use super::text;

/// What the walk keeps of one file.
#[derive(Default)]
pub(super) struct Collector<'t> {
    pub strings: Vec<Node<'t>>,
    /// Each call and each `x[…]` with the scope that holds it.
    pub calls: Vec<(Node<'t>, usize)>,
    /// The values of each name, with their scope: a method, or 0 for the
    /// file. A constant is always of the file.
    bindings: HashMap<&'t str, Vec<(usize, Node<'t>)>>,
}

impl<'t> Collector<'t> {
    /// The value of a name in a scope, else in the file, with its scope.
    pub(super) fn binding(&self, name: &str, scope: usize) -> Option<(usize, Node<'t>)> {
        let list = self.bindings.get(name)?;
        list.iter()
            .find(|(at, _)| *at == scope)
            .or_else(|| list.iter().find(|(at, _)| *at == 0))
            .copied()
    }
}

/// Walks a tree one time.
pub(super) fn collect<'t>(tree: &'t Tree, source: &'t str) -> Collector<'t> {
    let mut collector = Collector::default();
    // The methods around the node of the walk: (end byte, id).
    let mut scopes: Vec<(usize, usize)> = Vec::new();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        while scopes
            .last()
            .is_some_and(|(end, _)| *end <= node.start_byte())
        {
            scopes.pop();
        }
        let scope = scopes.last().map_or(0, |(_, id)| *id);
        match node.kind() {
            "string" => collector.strings.push(node),
            "call" | "element_reference" => collector.calls.push((node, scope)),
            "method" | "singleton_method" => scopes.push((node.end_byte(), node.id())),
            "assignment" | "optional_parameter" | "keyword_parameter" => {
                let (name, value) = match node.kind() {
                    "assignment" => (
                        node.child_by_field_name("left"),
                        node.child_by_field_name("right"),
                    ),
                    _ => (
                        node.child_by_field_name("name"),
                        node.child_by_field_name("value"),
                    ),
                };
                if let (Some(name), Some(value)) = (name, value) {
                    let at = match name.kind() {
                        "constant" => Some(0),
                        "identifier" => Some(scope),
                        _ => None,
                    };
                    if let Some(at) = at {
                        collector
                            .bindings
                            .entry(text(name, source))
                            .or_default()
                            .push((at, value));
                    }
                }
            }
            _ => {}
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return collector;
            }
        }
    }
}
