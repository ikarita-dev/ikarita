use tree_sitter::Node;

use super::collect::{Piece, pieces};
use super::nodes::kind;
use super::{arguments, bare, children, fixed_text, text};

/// The most nodes of a small function.
const NODES: usize = 200;

/// The parameter that each value of a small function ends with:
/// `def scoped(rule): return "/<org>{}".format(rule)` gives 0. So the end of
/// a path stays known when a function puts something before it (32g, D709).
pub(super) fn end_of(function: Node<'_>, source: &str) -> Option<usize> {
    if !text(function, source).contains("return") {
        return None;
    }
    let names: Vec<&str> = children(function.child_by_field_name("parameters")?)
        .into_iter()
        .map(|node| match node.kind() {
            "identifier" => text(node, source),
            _ => node
                .child_by_field_name("name")
                .or_else(|| node.named_child(0))
                .map_or("", |name| text(name, source)),
        })
        .collect();
    let mut todo = vec![function.child_by_field_name("body")?];
    let mut found: Option<&str> = None;
    let mut seen = 0;
    while let Some(node) = todo.pop() {
        seen += 1;
        if seen > NODES {
            return None;
        }
        match kind(node) {
            "return_statement" => {
                let end = end(*children(node).first()?, source)?;
                if found.is_some_and(|known| known != end) {
                    return None;
                }
                found = Some(end);
            }
            // The name can get another value.
            "assignment" | "augmented_assignment" => return None,
            "function_definition" | "class_definition" | "lambda" => {}
            _ => todo.extend(children(node)),
        }
    }
    let found = found?;
    names.iter().position(|name| *name == found)
}

/// The name at the end of a text.
fn end<'s>(value: Node<'_>, source: &'s str) -> Option<&'s str> {
    let value = bare(value);
    match value.kind() {
        "identifier" => Some(text(value, source)),
        "binary_operator" => {
            let sign = text(value.child_by_field_name("operator")?, source);
            let left = value.child_by_field_name("left")?;
            let of_format =
                sign == "%" && fixed_text(left, source).is_some_and(|text| text.ends_with("%s"));
            (sign == "+" || of_format).then(|| end(value.child_by_field_name("right")?, source))?
        }
        "string" | "concatenated_string" => match pieces(value, source)?.last()? {
            Piece::Value(last) => end(*last, source),
            Piece::Text(_) => None,
        },
        "call" => {
            let function = value.child_by_field_name("function")?;
            let format = fixed_text(function.child_by_field_name("object")?, source)?;
            let name = text(function.child_by_field_name("attribute")?, source);
            let given = arguments(value, source).plain;
            (name == "format" && format.ends_with("{}")).then(|| end(*given.last()?, source))?
        }
        _ => None,
    }
}
