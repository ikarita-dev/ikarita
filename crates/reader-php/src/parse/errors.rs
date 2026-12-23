use tree_sitter::{Node, Tree};

use super::text;

/// True for the one known gap of the grammar: the named argument `list:`,
/// which PHP accepts (31a, D558).
pub(crate) fn is_list_gap(node: Node<'_>, above: Option<&str>, source: &str) -> bool {
    node.is_error()
        && above == Some("arguments")
        && text(node, source)
            .strip_suffix(':')
            .is_some_and(|word| word.trim_end().eq_ignore_ascii_case("list"))
}

/// The nodes that hold a class or a function: after an error in or beside
/// one of them, the tree does not prove which code is in which class.
fn is_declaration(kind: &str) -> bool {
    matches!(
        kind,
        "class_declaration"
            | "interface_declaration"
            | "trait_declaration"
            | "enum_declaration"
            | "method_declaration"
            | "function_definition"
            | "class"
            | "interface"
            | "trait"
            | "enum"
    )
}

/// The errors of a tree (31a, "A file with an error"): if there is one,
/// and the first byte from which no fact counts. An error inside one
/// statement hides only itself; an error at the top of the file, or one
/// that swallowed a declaration, hides the rest of the file.
pub(super) fn errors(tree: &Tree, source: &str) -> (bool, usize) {
    let mut partial = false;
    let mut limit = usize::MAX;
    if !tree.root_node().has_error() {
        return (partial, limit);
    }
    let mut cursor = tree.walk();
    let mut above: Vec<&'static str> = Vec::new();
    loop {
        let node = cursor.node();
        let parent = above.last().copied();
        let mut descend = node.has_error();
        if node.is_missing() {
            partial = true;
        } else if node.is_error() && !is_list_gap(node, parent, source) {
            partial = true;
            let at_top = parent.is_none_or(|kind| {
                matches!(
                    kind,
                    "program" | "declaration_list" | "enum_declaration_list"
                )
            });
            if at_top || holds_declaration(node) {
                limit = limit.min(node.start_byte());
            }
            descend = false;
        }
        if descend && cursor.goto_first_child() {
            above.push(node.kind());
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return (partial, limit);
            }
            above.pop();
        }
    }
}

fn holds_declaration(error: Node<'_>) -> bool {
    let mut cursor = error.walk();
    let mut depth = 0_usize;
    loop {
        if is_declaration(cursor.node().kind()) {
            return true;
        }
        if cursor.goto_first_child() {
            depth += 1;
            continue;
        }
        while depth == 0 || !cursor.goto_next_sibling() {
            if depth == 0 || !cursor.goto_parent() {
                return false;
            }
            depth -= 1;
        }
    }
}

/// True when the tree has an error besides the known gap.
pub(crate) fn has_error(tree: &Tree, source: &str) -> bool {
    errors(tree, source).0
}
