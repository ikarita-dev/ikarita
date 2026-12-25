//! The outline of a file: its declarations, one after the other.

use tree_sitter::{Node, Tree};

use super::body::Body;
use super::types::named_results;
use super::{Function, Outline, declared};
use crate::patterns::{items, text};

/// The outline of a file that parses.
pub(crate) fn outline(tree: &Tree, source: &str) -> Outline {
    let mut found = Outline {
        functions: vec![Function::default()],
        ..Outline::default()
    };
    let mut package = Body::new(source, super::STEPS);
    let mut left = super::STEPS;
    for node in items(tree.root_node()) {
        match node.kind() {
            "type_declaration" => declared::types(node, source, &mut found.types),
            "var_declaration" | "const_declaration" => {
                package.globals(node, &mut found.globals);
            }
            "function_declaration" | "method_declaration" => {
                let mut body = Body::new(source, left);
                let function = function(node, source, &mut body);
                found.over |= body.over;
                left = left.saturating_sub(function.steps.len());
                found.functions.push(function);
            }
            _ => {}
        }
    }
    found.over |= package.over;
    let (steps, closures) = package.parts();
    found.functions[0].steps = steps;
    found.functions[0].closures = closures;
    found
}

fn function<'s>(node: Node<'_>, source: &'s str, body: &mut Body<'s>) -> Function {
    let mut found = Function {
        name: node
            .child_by_field_name("name")
            .map_or_else(String::new, |name| text(name, source).to_owned()),
        ..Function::default()
    };
    if let Some(receiver) = node.child_by_field_name("receiver")
        && let Some((name, ty)) = super::types::parameters(receiver, source)
            .into_iter()
            .next()
    {
        if let super::TypeText::Own(own) = &ty {
            found.owner = Some(own.clone());
        }
        body.declare_typed(name, ty);
    }
    if let Some(list) = node.child_by_field_name("parameters") {
        found.parameters = body.parameters(None, list);
    }
    let results = named_results(node, source);
    for (at, (name, ty)) in results.iter().enumerate() {
        if !name.is_empty() {
            let own = body.declare_typed(name, ty.clone());
            if at == 0 {
                body.gives.push(own);
            }
        }
    }
    found.results = results.into_iter().map(|(_, ty)| ty).collect();
    if let Some(block) = node.child_by_field_name("body") {
        body.visit(block, 0);
    }
    found.gives = std::mem::take(&mut body.gives);
    (found.steps, found.closures) = body.parts();
    found
}
