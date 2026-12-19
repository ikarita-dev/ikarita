//! The reads of an environment variable (27c, "Variables"): `ENV["NAME"]`,
//! `ENV.fetch("NAME")` with or without a default or a block,
//! `ENV.key?("NAME")` and `ENV.include?("NAME")`; and the local addresses
//! (27c, "Local addresses", D441).

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::{fixed_text, line_of, text};

/// One read of `ENV`: its name, or `None` for a name that is not a fixed
/// text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct EnvRead {
    pub name: Option<String>,
    pub line: u32,
    /// The default of `ENV.fetch`: a constant name or a fixed text.
    pub default: Option<String>,
}

/// A string `http://127.0.0.1:<port>…` or `http://localhost:<port>…`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct LocalAddress {
    pub port: u16,
    pub address: String,
    /// The variable that `ENV.fetch` reads with this address as its
    /// default, directly or through the constant that holds it.
    pub variable: Option<String>,
    /// The constant that the string is assigned to, until the file ends.
    #[serde(skip)]
    pub constant: Option<String>,
    pub line: u32,
}

/// The port of a local address, if the text is one.
fn port_of(address: &str) -> Option<u16> {
    let rest = address
        .strip_prefix("http://127.0.0.1:")
        .or_else(|| address.strip_prefix("http://localhost:"))?;
    let digits: &str = &rest[..rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len())];
    digits.parse().ok().filter(|port| *port > 0)
}

/// The local address that a string node is, if any, with the constant
/// that it is assigned to (`ENDPOINT = "http://…".freeze`). The search
/// up the tree runs only for such a rare string.
pub(super) fn local(node: Node<'_>, source: &str) -> Option<LocalAddress> {
    let address = fixed_text(node, source)?;
    let port = port_of(&address)?;
    let mut up = node.parent();
    if up.is_some_and(|call| call.kind() == "call") {
        up = up.and_then(|call| call.parent());
    }
    let constant = up
        .filter(|assignment| assignment.kind() == "assignment")
        .and_then(|assignment| assignment.child_by_field_name("left"))
        .filter(|left| left.kind() == "constant")
        .map(|left| text(left, source).to_owned());
    Some(LocalAddress {
        port,
        address,
        variable: None,
        constant,
        line: line_of(node),
    })
}

/// Gives each local address the variable whose default it is.
pub(super) fn link(locals: &mut [LocalAddress], reads: &[EnvRead]) {
    for local in locals {
        local.variable = reads
            .iter()
            .find(|read| {
                read.default.as_deref().is_some_and(|default| {
                    default == local.address || Some(default) == local.constant.as_deref()
                })
            })
            .and_then(|read| read.name.clone());
    }
}

fn is_env(node: Option<Node<'_>>, source: &str) -> bool {
    node.is_some_and(|node| node.kind() == "constant" && text(node, source) == "ENV")
}

/// The read of `ENV` that a node is, if any. An assignment to `ENV[…]` is
/// no read: the walk does not call this for it.
pub(super) fn read(node: Node<'_>, source: &str) -> Option<EnvRead> {
    let mut default = None;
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
            let list = node.child_by_field_name("arguments");
            default = list
                .and_then(|list| list.named_child(1))
                .and_then(|second| match second.kind() {
                    "constant" => Some(text(second, source).to_owned()),
                    _ => fixed_text(second, source),
                });
            list.and_then(|list| list.named_child(0))
        }
        _ => return None,
    };
    Some(EnvRead {
        name: argument.and_then(|argument| fixed_text(argument, source)),
        line: line_of(node),
        default,
    })
}
