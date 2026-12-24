//! What the Go patterns read in a syntax tree of tree-sitter (05c): the
//! text and the line of a node, a string literal, the local name of an
//! import, `<pkg>.X` and `<pkg>.T`, and a walk of the tree with a stack of
//! its own, so that deep code cannot overflow the stack.

use tree_sitter::{Node, Tree};

use crate::literal::string_value;
use crate::parse::line_of;

/// The text of a node.
pub(crate) fn text<'s>(node: Node<'_>, source: &'s str) -> &'s str {
    source.get(node.byte_range()).unwrap_or("")
}

/// The line of the start of a node.
pub(crate) fn line(node: Node<'_>) -> u32 {
    line_of(node.start_position().row)
}

/// The value of a string literal node, or `None` for each other node.
pub(crate) fn string_literal(node: Node<'_>, source: &str) -> Option<String> {
    match node.kind() {
        "interpreted_string_literal" | "raw_string_literal" => string_value(text(node, source)),
        _ => None,
    }
}

/// The node inside parentheses.
pub(crate) fn unparen(mut node: Node<'_>) -> Node<'_> {
    while node.kind() == "parenthesized_expression" {
        match node.named_child(0) {
            Some(inner) => node = inner,
            None => break,
        }
    }
    node
}

/// The named children of a node that are not comments: the arguments of
/// an `argument_list`, the expressions of an `expression_list`.
pub(crate) fn items(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .filter(|child| child.kind() != "comment")
        .collect()
}

/// The children of a field of a node: each name of a declaration.
pub(crate) fn field_children<'t>(node: Node<'t>, field: &str) -> Vec<Node<'t>> {
    let mut cursor = node.walk();
    node.children_by_field_name(field, &mut cursor).collect()
}

/// One step of a walk: a node is entered, then left after each node
/// inside it.
#[derive(Clone, Copy)]
pub(crate) enum Step<'t> {
    Enter(Node<'t>),
    Leave(Node<'t>),
}

/// Walks the node and each node inside it in source order, with the
/// cursor of tree-sitter: no recursion, and each node is entered and left
/// once. The nodes inside a node that `skip` accepts are not walked; the
/// node itself is.
pub(crate) fn walk_skipping<'t>(
    root: Node<'t>,
    skip: &dyn Fn(Node<'t>) -> bool,
    mut each: impl FnMut(Step<'t>),
) {
    let mut cursor = root.walk();
    loop {
        let node = cursor.node();
        each(Step::Enter(node));
        let inside = node.id() == root.id() || !skip(node);
        if inside && cursor.goto_first_child() {
            continue;
        }
        loop {
            each(Step::Leave(cursor.node()));
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                return;
            }
        }
    }
}

/// Walks the node and each node inside it.
pub(crate) fn walk<'t>(root: Node<'t>, each: impl FnMut(Step<'t>)) {
    walk_skipping(root, &|_| false, each);
}

/// The node and each node inside it, in source order.
pub(crate) fn nodes(root: Node<'_>) -> Vec<Node<'_>> {
    let mut found = Vec::new();
    walk(root, |step| {
        if let Step::Enter(node) = step {
            found.push(node);
        }
    });
    found
}

/// The local names of the imports of a file whose path is accepted (05c):
/// the alias when it is not `_` or `.`, else the last segment of the path,
/// or the segment before a major version. A dot or a blank import gives no
/// name.
pub(crate) fn local_names(tree: &Tree, source: &str, accept: fn(&str) -> bool) -> Vec<String> {
    let mut names = Vec::new();
    let root = tree.root_node();
    let mut specs = Vec::new();
    for declaration in items(root)
        .into_iter()
        .filter(|node| node.kind() == "import_declaration")
    {
        for child in items(declaration) {
            match child.kind() {
                "import_spec" => specs.push(child),
                "import_spec_list" => specs.extend(
                    items(child)
                        .into_iter()
                        .filter(|spec| spec.kind() == "import_spec"),
                ),
                _ => {}
            }
        }
    }
    for spec in specs {
        let Some(path) = spec
            .child_by_field_name("path")
            .and_then(|path| string_literal(path, source))
        else {
            continue;
        };
        if !accept(&path) {
            continue;
        }
        match spec.child_by_field_name("name") {
            Some(name) if name.kind() == "package_identifier" => {
                names.push(text(name, source).to_owned());
            }
            Some(_) => {}
            None => names.push(default_name(&path).to_owned()),
        }
    }
    names
}

/// The last segment of an import path, or the segment before it when the
/// last is a major version (`v2`, `v5`).
pub(crate) fn default_name(path: &str) -> &str {
    let mut segments = path.rsplit('/');
    let last = segments.next().unwrap_or(path);
    if is_major_version(last) {
        segments.next().unwrap_or(last)
    } else {
        last
    }
}

/// True for `v<number>` with a number of 2 or more, as a major version of
/// a module path.
pub(crate) fn is_major_version(segment: &str) -> bool {
    segment
        .strip_prefix('v')
        .filter(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|digits| digits.parse::<u64>().ok())
        .is_some_and(|number| number >= 2)
}

/// True when the path is the library or the library with a major
/// version.
pub(crate) fn is_library(path: &str, library: &str) -> bool {
    path.strip_prefix(library)
        .is_some_and(|rest| rest.is_empty() || rest.strip_prefix('/').is_some_and(is_major_version))
}

/// True when the node is `<pkg>.<field>`: a `selector_expression` whose
/// operand is one of the local names, or a `qualified_type`.
pub(crate) fn is_qualified(
    node: Node<'_>,
    source: &str,
    names: &[String],
    fields: &[&str],
) -> bool {
    let (package, name) = match node.kind() {
        "selector_expression" => (
            node.child_by_field_name("operand"),
            node.child_by_field_name("field"),
        ),
        "qualified_type" => (
            node.child_by_field_name("package"),
            node.child_by_field_name("name"),
        ),
        _ => return false,
    };
    let (Some(package), Some(name)) = (package, name) else {
        return false;
    };
    matches!(package.kind(), "identifier" | "package_identifier")
        && names.iter().any(|known| known == text(package, source))
        && fields.contains(&text(name, source))
}

/// The name of the function or the method of a call, with the operand
/// before it.
pub(crate) fn call_name<'t, 's>(
    call: Node<'t>,
    source: &'s str,
) -> Option<(Option<Node<'t>>, &'s str)> {
    if call.kind() != "call_expression" {
        return None;
    }
    let function = unparen(call.child_by_field_name("function")?);
    match function.kind() {
        "identifier" => Some((None, text(function, source))),
        "selector_expression" => Some((
            Some(unparen(function.child_by_field_name("operand")?)),
            text(function.child_by_field_name("field")?, source),
        )),
        _ => None,
    }
}

/// The method name and the operand of a call `<operand>.<method>(…)`, with
/// its arguments.
pub(crate) fn method_call<'t, 's>(
    node: Node<'t>,
    source: &'s str,
) -> Option<(&'s str, Node<'t>, Vec<Node<'t>>)> {
    if node.kind() != "call_expression" {
        return None;
    }
    let function = unparen(node.child_by_field_name("function")?);
    if function.kind() != "selector_expression" {
        return None;
    }
    let field = function.child_by_field_name("field")?;
    let operand = function.child_by_field_name("operand")?;
    let arguments = items(node.child_by_field_name("arguments")?);
    Some((text(field, source), operand, arguments))
}

#[cfg(test)]
mod tests;
