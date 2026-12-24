use tree_sitter::{Node, Tree};

use super::text;

/// True for the two known gaps of the grammar (32e, D629): `lazy` before an
/// import (Python 3.15), and the default of a type parameter,
/// `class C[T = int]` (Python 3.13).
fn is_known_gap(node: Node<'_>, above: Option<&str>, source: &str) -> bool {
    if !node.is_error() {
        return false;
    }
    let text = text(node, source).trim();
    let lazy = text == "lazy"
        && node.next_sibling().is_some_and(|next| {
            matches!(next.kind(), "import_statement" | "import_from_statement")
        });
    let default = above == Some("type_parameter")
        && text.strip_suffix('=').is_some_and(|name| {
            name.trim_end()
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_')
        });
    lazy || default
}

/// The errors of a tree (32e, "A file with an error"): if there is one, and
/// the first byte from which no fact counts. An error hides only itself;
/// when the root is an error, the rest of the file after the first one is
/// not sure.
pub(super) fn errors(tree: &Tree, source: &str) -> (bool, usize) {
    let root = tree.root_node();
    if !root.has_error() {
        return (false, usize::MAX);
    }
    let mut partial = root.is_error();
    let mut limit = usize::MAX;
    let mut cursor = tree.walk();
    if !cursor.goto_first_child() {
        return (true, 0);
    }
    let mut above: Vec<&'static str> = vec![root.kind()];
    loop {
        let node = cursor.node();
        let mut descend = node.has_error();
        let wrong = node.is_missing()
            || (node.is_error() && !is_known_gap(node, above.last().copied(), source));
        if wrong {
            partial = true;
            if root.is_error() {
                return (true, limit.min(node.start_byte()));
            }
        }
        if node.is_error() {
            descend = false;
        }
        if descend && cursor.goto_first_child() {
            above.push(node.kind());
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() || above.len() == 1 {
                if root.is_error() {
                    limit = 0;
                }
                return (partial, limit);
            }
            above.pop();
        }
    }
}

/// True when the tree has an error besides the known gaps.
pub(crate) fn has_error(tree: &Tree, source: &str) -> bool {
    errors(tree, source).0
}
