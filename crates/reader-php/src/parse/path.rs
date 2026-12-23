use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::{fixed_text, text};

/// Where a path of a `require` starts (31c, D569).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum Start {
    /// The folder of the file (`__DIR__`), this many folders up.
    Dir(u32),
    /// A plain text: PHP looks in the include path, the folder of the file
    /// and the folder of the script that started.
    Plain,
}

/// A path whose text is fixed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Fixed {
    pub start: Start,
    pub path: String,
}

/// The constants of the file whose value is a path, for example
/// `define('ROOT', __DIR__)`.
pub(super) type Constants = HashMap<String, Fixed>;

/// The deepest expression that counts: a longer chain is no path of a
/// person.
const DEPTH: usize = 32;

/// The path of an expression, or `None` when it is not a fixed text.
pub(super) fn fixed(node: Node<'_>, source: &str, constants: &Constants) -> Option<Fixed> {
    eval(node, source, constants, 0)
}

fn eval(node: Node<'_>, source: &str, constants: &Constants, depth: usize) -> Option<Fixed> {
    if depth > DEPTH {
        return None;
    }
    let deeper = |node| eval(node, source, constants, depth + 1);
    match node.kind() {
        "string" | "encapsed_string" => Some(Fixed {
            start: Start::Plain,
            path: fixed_text(node, source)?,
        }),
        "parenthesized_expression" => deeper(node.named_child(0)?),
        "name" => match text(node, source) {
            "__DIR__" => Some(Fixed {
                start: Start::Dir(0),
                path: String::new(),
            }),
            "DIRECTORY_SEPARATOR" => Some(Fixed {
                start: Start::Plain,
                path: "/".to_owned(),
            }),
            name => constants.get(name).cloned(),
        },
        "binary_expression" => {
            let operator = node.child_by_field_name("operator")?;
            if text(operator, source) != "." {
                return None;
            }
            let left = deeper(node.child_by_field_name("left")?)?;
            let right = deeper(node.child_by_field_name("right")?)?;
            (right.start == Start::Plain).then(|| Fixed {
                start: left.start,
                path: format!("{}{}", left.path, right.path),
            })
        }
        "function_call_expression" => dirname(node, source, constants, depth),
        _ => None,
    }
}

/// `dirname(__FILE__)`, `dirname(__DIR__)` and `dirname(__DIR__, 2)`.
fn dirname(node: Node<'_>, source: &str, constants: &Constants, depth: usize) -> Option<Fixed> {
    let function = node.child_by_field_name("function")?;
    if !text(function, source)
        .trim_start_matches('\\')
        .eq_ignore_ascii_case("dirname")
    {
        return None;
    }
    let arguments = node.child_by_field_name("arguments")?;
    let argument = |at: u32| {
        arguments
            .named_child(at)
            .and_then(|node| node.named_child(0))
    };
    let levels: u32 = match argument(1) {
        Some(node) => text(node, source).parse().ok()?,
        None => 1,
    };
    let inner = argument(0)?;
    if text(inner, source) == "__FILE__" {
        return Some(Fixed {
            start: Start::Dir(levels.checked_sub(1)?),
            path: String::new(),
        });
    }
    let of = eval(inner, source, constants, depth + 1)?;
    match of.start {
        Start::Dir(up) if of.path.is_empty() => Some(Fixed {
            start: Start::Dir(up.checked_add(levels)?),
            path: String::new(),
        }),
        _ => None,
    }
}

/// The constant of `define('X', …)`, with its path.
pub(super) fn define(
    call: Node<'_>,
    source: &str,
    constants: &Constants,
) -> Option<(String, Fixed)> {
    let arguments = call.child_by_field_name("arguments")?;
    let argument = |at: u32| {
        arguments
            .named_child(at)
            .and_then(|node| node.named_child(0))
    };
    Some((
        fixed_text(argument(0)?, source)?,
        fixed(argument(1)?, source, constants)?,
    ))
}

/// The constant of `const X = …;`, with its path.
pub(super) fn constant(
    element: Node<'_>,
    source: &str,
    constants: &Constants,
) -> Option<(String, Fixed)> {
    let name = element.named_child(0)?;
    let value = element.named_child(1)?;
    Some((
        text(name, source).to_owned(),
        fixed(value, source, constants)?,
    ))
}
