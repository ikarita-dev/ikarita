//! One chain of calls (33h): `Repair.finished.find(id)` has the root
//! `Repair` and the calls `finished` and `find`.

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::constant::constant_path;
use super::text;

mod record;

/// The most calls of one chain.
const LINKS: usize = 40;
/// The calls whose symbols name associations.
const LOADS: [&str; 6] = [
    "includes",
    "preload",
    "eager_load",
    "joins",
    "left_joins",
    "left_outer_joins",
];
/// The calls whose first argument says what they use.
const WITH_ARGUMENT: [&str; 9] = [
    "render",
    "authorize",
    "policy",
    "policy_scope",
    "send",
    "public_send",
    "merge",
    "becomes",
    "becomes!",
];

/// Where a chain starts.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) enum Root {
    Const(String),
    /// `@repair`.
    Held(String),
    /// A local name or a call with no receiver.
    Name(Link),
    This,
    /// `super`.
    Above,
    Other,
}

/// One call.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) struct Link {
    pub name: String,
    /// The associations that it loads.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub argument: Option<Box<Chain>>,
    /// What the code around a `save` says of the record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new: Option<bool>,
    /// True for `save(validate: false)`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unchecked: bool,
}

impl Link {
    pub(crate) fn named(name: &str) -> Self {
        Link {
            name: name.to_owned(),
            words: Vec::new(),
            argument: None,
            new: None,
            unchecked: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) struct Chain {
    pub root: Root,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
}

/// The chain of an expression; `None` for one that says nothing.
pub(super) fn chain(node: Node<'_>, source: &str) -> Option<Chain> {
    let mut links = Vec::new();
    let mut current = node;
    let root = loop {
        if links.len() > LINKS {
            break Root::Other;
        }
        match current.kind() {
            "constant" | "scope_resolution" => {
                break constant_path(current, source).map_or(Root::Other, Root::Const);
            }
            "instance_variable" => break Root::Held(text(current, source).to_owned()),
            "identifier" => break Root::Name(named(current, text(current, source), source)),
            "self" => break Root::This,
            "super" => break Root::Above,
            "call" => {
                let method = current.child_by_field_name("method");
                let name = method.map_or("call", |method| text(method, source));
                let own = link(current, name, source);
                match current.child_by_field_name("receiver") {
                    Some(receiver) => {
                        links.push(own);
                        current = receiver;
                    }
                    None if name == "super" => break Root::Above,
                    None => break Root::Name(own),
                }
            }
            "element_reference" => {
                links.push(Link::named("[]"));
                match current.child_by_field_name("object") {
                    Some(object) => current = object,
                    None => break Root::Other,
                }
            }
            "parenthesized_statements" if current.named_child_count() == 1 => {
                match current.named_child(0) {
                    Some(inner) => current = inner,
                    None => break Root::Other,
                }
            }
            _ => break Root::Other,
        }
    };
    links.reverse();
    let found = Chain { root, links };
    (found.root != Root::Other).then_some(found)
}

fn named(call: Node<'_>, name: &str, source: &str) -> Link {
    let mut own = Link::named(name);
    if matches!(name, "save" | "save!") {
        own.new = record::is_new(call, source);
        own.unchecked = record::is_unchecked(call, source);
    }
    own
}

fn link(call: Node<'_>, name: &str, source: &str) -> Link {
    let mut own = named(call, name, source);
    let Some(arguments) = call.child_by_field_name("arguments") else {
        return own;
    };
    if LOADS.contains(&name) {
        symbols(arguments, source, &mut own.words, 0);
    }
    if WITH_ARGUMENT.contains(&name) {
        let mut cursor = arguments.walk();
        let symbols = arguments.named_children(&mut cursor);
        for symbol in symbols.filter(|own| own.kind() == "simple_symbol") {
            let name = text(symbol, source).trim_start_matches(':');
            own.words.push(name.to_owned());
        }
        let first = arguments.named_child(0);
        own.argument = first.and_then(|first| {
            if first.kind() == "simple_symbol" {
                return None;
            }
            // `render partial: "x", collection: @repairs` names its view.
            chain(first, source).map(Box::new)
        });
    }
    own
}

/// Each symbol of the arguments, a key of a hash before its value.
fn symbols(node: Node<'_>, source: &str, found: &mut Vec<String>, depth: usize) {
    if depth > 8 {
        return;
    }
    match node.kind() {
        "simple_symbol" | "hash_key_symbol" | "bare_symbol" => {
            found.push(text(node, source).trim_matches(':').to_owned());
        }
        "argument_list" | "array" | "symbol_array" | "hash" | "pair" => {
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                symbols(child, source, found, depth + 1);
            }
        }
        _ => {}
    }
}

/// The chain of the value of an expression or of the last statement.
pub(super) fn value(node: Node<'_>, source: &str) -> Option<Chain> {
    let mut current = node;
    for _ in 0..32 {
        let next = match current.kind() {
            "body_statement"
            | "then"
            | "else"
            | "block_body"
            | "begin"
            | "parenthesized_statements" => last(current),
            "assignment" | "operator_assignment" => current.child_by_field_name("right"),
            "binary" => {
                let sign = current.child_by_field_name("operator");
                match sign.map(|sign| text(sign, source)) {
                    Some("||" | "or") => current.child_by_field_name("left"),
                    Some("&&" | "and") => current.child_by_field_name("right"),
                    _ => return None,
                }
            }
            "conditional" | "if" | "unless" => current.child_by_field_name("consequence"),
            "if_modifier" | "unless_modifier" => current.child_by_field_name("body"),
            "return" => current.named_child(0),
            "argument_list" if current.named_child_count() == 1 => current.named_child(0),
            _ => return chain(current, source),
        };
        current = next?;
    }
    None
}

/// The last statement; a `rescue` is no statement.
fn last(node: Node<'_>) -> Option<Node<'_>> {
    let mut cursor = node.walk();
    let all = node.named_children(&mut cursor);
    all.filter(|own| !matches!(own.kind(), "comment" | "rescue" | "ensure" | "else"))
        .last()
}
