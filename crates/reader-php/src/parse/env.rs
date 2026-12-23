use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::{fixed_text, line_of, text};

/// One read of an environment variable (31c, D574): its name, or `None`
/// for a name that is not a fixed text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct EnvRead {
    pub name: Option<String>,
    pub line: u32,
}

/// `env('X')`, `getenv('X')`, `Env::get('X')`, `$_ENV['X']` and
/// `#[Autowire(env: 'X')]`.
pub(super) fn read(kind: &str, node: Node<'_>, source: &str) -> Option<EnvRead> {
    let of = |value: Node<'_>| {
        Some(EnvRead {
            name: fixed_text(value, source).filter(|name| is_name(name)),
            line: line_of(node),
        })
    };
    match kind {
        "function_call_expression" => {
            let function = text(node.child_by_field_name("function")?, source);
            let name = function.trim_start_matches('\\');
            // `getenv()` with no name gives all variables.
            matches!(name, "env" | "getenv")
                .then(|| first(node))
                .flatten()
                .and_then(of)
        }
        "scoped_call_expression" => {
            let scope = text(node.child_by_field_name("scope")?, source);
            let name = text(node.child_by_field_name("name")?, source);
            (scope.rsplit('\\').next() == Some("Env") && name == "get")
                .then(|| first(node))
                .flatten()
                .and_then(of)
        }
        "subscript_expression" => {
            let array = text(node.named_child(0)?, source);
            (array == "$_ENV")
                .then(|| node.named_child(1))
                .flatten()
                .and_then(of)
        }
        "attribute" => {
            let name = text(node.named_child(0)?, source);
            if name.rsplit('\\').next() != Some("Autowire") {
                return None;
            }
            let arguments = node.child_by_field_name("parameters")?;
            let mut cursor = arguments.walk();
            let value = arguments.named_children(&mut cursor).find_map(|argument| {
                let name = argument.child_by_field_name("name")?;
                (text(name, source) == "env")
                    .then(|| argument.named_child(1))
                    .flatten()
            })?;
            of(value)
        }
        _ => None,
    }
}

/// The value of the first argument of a call.
fn first(call: Node<'_>) -> Option<Node<'_>> {
    call.child_by_field_name("arguments")?
        .named_child(0)?
        .named_child(0)
}

fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

/// The engine of `new PDO('mysql:host=…')`: only the word before the first
/// `:` of the text, never the rest of it (31c, D606; D301).
pub(super) fn pdo(node: Node<'_>, source: &str) -> Option<(String, u32)> {
    let class = text(node.named_child(0)?, source);
    if !class.trim_start_matches('\\').eq_ignore_ascii_case("PDO") {
        return None;
    }
    let mut cursor = node.walk();
    let arguments = node
        .named_children(&mut cursor)
        .find(|child| child.kind() == "arguments")?;
    let mut value = arguments.named_child(0)?.named_child(0)?;
    while value.kind() == "binary_expression" {
        value = value.child_by_field_name("left")?;
    }
    if !matches!(value.kind(), "string" | "encapsed_string") {
        return None;
    }
    let start = value
        .named_child(0)
        .filter(|node| node.kind() == "string_content")?;
    let (engine, _) = text(start, source).split_once(':')?;
    is_name(engine).then(|| (engine.to_ascii_lowercase(), line_of(node)))
}
