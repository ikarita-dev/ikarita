//! The types as the code writes them, and the lists of parameters.

use tree_sitter::Node;

use super::TypeText;
use crate::patterns::{items, text};

/// The deepest type that the outline follows.
const DEEPEST: usize = 20;

/// The type of a node.
pub(super) fn type_of(node: Node<'_>, source: &str) -> TypeText {
    deep(node, source, 0)
}

fn deep(node: Node<'_>, source: &str, depth: usize) -> TypeText {
    if depth > DEEPEST {
        return TypeText::Unknown;
    }
    let field = |name: &str| node.child_by_field_name(name);
    let inner =
        |own: Option<Node<'_>>| own.map_or(TypeText::Unknown, |own| deep(own, source, depth + 1));
    match node.kind() {
        "type_identifier" | "identifier" => TypeText::Own(text(node, source).to_owned()),
        "qualified_type" => match (field("package"), field("name")) {
            (Some(package), Some(name)) => TypeText::Of(
                text(package, source).to_owned(),
                text(name, source).to_owned(),
            ),
            _ => TypeText::Unknown,
        },
        // `x.T` in the place of an expression.
        "selector_expression" => match (field("operand"), field("field")) {
            (Some(package), Some(name)) if package.kind() == "identifier" => TypeText::Of(
                text(package, source).to_owned(),
                text(name, source).to_owned(),
            ),
            _ => TypeText::Unknown,
        },
        "pointer_type" | "parenthesized_type" => inner(items(node).first().copied()),
        "generic_type" => inner(field("type")),
        "slice_type" | "array_type" | "implicit_length_array_type" => {
            TypeText::List(Box::new(inner(field("element"))))
        }
        "map_type" | "channel_type" => TypeText::List(Box::new(inner(field("value")))),
        "function_type" => TypeText::Function(results(node, source)),
        _ => TypeText::Unknown,
    }
}

/// The names and the types of a parameter list. A parameter with no name
/// has an empty one.
pub(super) fn parameters<'s>(list: Node<'_>, source: &'s str) -> Vec<(&'s str, TypeText)> {
    let mut found = Vec::new();
    for item in items(list) {
        let many = item.kind() == "variadic_parameter_declaration";
        if !many && item.kind() != "parameter_declaration" {
            continue;
        }
        let ty = item
            .child_by_field_name("type")
            .map_or(TypeText::Unknown, |ty| type_of(ty, source));
        let ty = if many {
            TypeText::List(Box::new(ty))
        } else {
            ty
        };
        let names = crate::patterns::field_children(item, "name");
        if names.is_empty() {
            found.push(("", ty));
            continue;
        }
        for name in names {
            found.push((text(name, source), ty.clone()));
        }
    }
    found
}

/// The types of the results of a function.
pub(super) fn results(function: Node<'_>, source: &str) -> Vec<TypeText> {
    named_results(function, source)
        .into_iter()
        .map(|(_, ty)| ty)
        .collect()
}

/// The results of a function with their names.
pub(super) fn named_results<'s>(function: Node<'_>, source: &'s str) -> Vec<(&'s str, TypeText)> {
    match function.child_by_field_name("result") {
        None => Vec::new(),
        Some(list) if list.kind() == "parameter_list" => parameters(list, source),
        Some(one) => vec![("", type_of(one, source))],
    }
}
