//! The reads of an environment variable (27c, "Variables"): `ENV["NAME"]`,
//! `ENV.fetch("NAME")` with or without a default or a block,
//! `ENV.key?("NAME")` and `ENV.include?("NAME")`.

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::{fixed_text, line_of, text};

/// One read of `ENV`: its name, or `None` for a name that is not a fixed
/// text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct EnvRead {
    pub name: Option<String>,
    pub line: u32,
}

fn is_env(node: Option<Node<'_>>, source: &str) -> bool {
    node.is_some_and(|node| node.kind() == "constant" && text(node, source) == "ENV")
}

/// The read of `ENV` that a node is, if any. An assignment to `ENV[…]` is
/// no read: the walk does not call this for it.
pub(super) fn read(node: Node<'_>, source: &str) -> Option<EnvRead> {
    let argument = match node.kind() {
        "element_reference" if is_env(node.child_by_field_name("object"), source) => {
            node.named_child(1)
        }
        "call" if is_env(node.child_by_field_name("receiver"), source) => {
            let method = node.child_by_field_name("method")?;
            if !matches!(
                text(method, source),
                "fetch" | "key?" | "include?" | "has_key?"
            ) {
                return None;
            }
            node.child_by_field_name("arguments")
                .and_then(|list| list.named_child(0))
        }
        _ => return None,
    };
    Some(EnvRead {
        name: argument.and_then(|argument| fixed_text(argument, source)),
        line: line_of(node),
    })
}
