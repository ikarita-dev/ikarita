//! The command literals of the pattern `cobra-command` (05c, "cobra
//! commands", steps 1 and 2): a composite literal of the type
//! `cobra.Command`, its name and its `Run`, and a constructor.

use tree_sitter::Node;

use crate::patterns::node::{
    field_children, is_library, is_qualified, items, line, string_literal, text,
};

/// True for the import path of cobra.
pub(crate) fn is_cobra(path: &str) -> bool {
    is_library(path, "github.com/spf13/cobra")
}

/// One command literal.
#[derive(Clone, Debug)]
pub(crate) struct Command {
    pub file: usize,
    /// The name from `Use`, up to the first space; `None` for no name.
    pub name: Option<String>,
    /// The line of the field `Use`, or of the literal when it has none.
    pub line: u32,
    /// The line of the literal.
    pub literal_line: u32,
    /// The literal has a field `Run` or `RunE`.
    pub runs: bool,
}

/// The command of a composite literal of the type `cobra.Command`.
pub(crate) fn command_of(
    node: Node<'_>,
    source: &str,
    names: &[String],
    file: usize,
) -> Option<Command> {
    if node.kind() != "composite_literal" {
        return None;
    }
    let ty = node.child_by_field_name("type")?;
    if !is_qualified(ty, source, names, &["Command"]) {
        return None;
    }
    let mut command = Command {
        file,
        name: None,
        line: line(node),
        literal_line: line(node),
        runs: false,
    };
    let body = node.child_by_field_name("body")?;
    for element in items(body) {
        if element.kind() != "keyed_element" {
            continue;
        }
        let key = element
            .child_by_field_name("key")
            .and_then(|key| key.named_child(0));
        let key = key.map_or("", |key| text(key, source));
        let value = element
            .child_by_field_name("value")
            .and_then(|value| value.named_child(0));
        match key {
            "Use" => {
                command.line = line(element);
                command.name = value
                    .and_then(|value| string_literal(value, source))
                    .map(|value| value.split(' ').next().unwrap_or("").to_owned())
                    .filter(|name| !name.is_empty());
            }
            "Run" | "RunE" => command.runs = true,
            _ => {}
        }
    }
    Some(command)
}

/// True for a function with no receiver and the one result
/// `*cobra.Command`.
pub(crate) fn is_constructor(function: Node<'_>, source: &str, names: &[String]) -> bool {
    let Some(result) = function.child_by_field_name("result") else {
        return false;
    };
    let ty = if result.kind() == "parameter_list" {
        let list = items(result);
        match list.as_slice() {
            [one]
                if one.kind() == "parameter_declaration"
                    && field_children(*one, "name").len() <= 1 =>
            {
                one.child_by_field_name("type")
            }
            _ => None,
        }
    } else {
        Some(result)
    };
    ty.filter(|ty| ty.kind() == "pointer_type")
        .and_then(|ty| ty.named_child(0))
        .is_some_and(|inner| is_qualified(inner, source, names, &["Command"]))
}
