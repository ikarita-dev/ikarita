//! A Ruby file of calls as data (27e, "The routes", "The inflection
//! rules"): `config/routes.rb`, `config/routes/<name>.rb` and
//! `config/initializers/inflections.rb`. The parse child gives each call
//! of a statement with its literal arguments and the call whose block
//! holds it; the reader gives them their meaning. No code runs. Both
//! branches of an `if` and the block of a loop are walked: the map shows
//! the code. The list is flat, so a deep file needs no deep reply.

use ikarita_model::HOLE;
use serde::{Deserialize, Serialize};
use tree_sitter::{Node, Tree};

use super::constant::constant_path;
use super::{first_error, fixed_text, line_of, text};

/// The most calls of one file (as `Budget::ITEMS` of 03c).
pub(crate) const CALLS: usize = 20_000;
/// The deepest list or pair of an argument that the parse reads.
const DEPTH: usize = 4;
/// The longest text of a receiver that the parse keeps.
const RECEIVER: usize = 200;

/// One literal argument of a call.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Arg {
    /// `:orders`, `%i[a b]` items.
    Sym(String),
    /// A string with no interpolation.
    Str(String),
    /// A string with an interpolation: `…` for each part that is not fixed.
    Open(String),
    /// `[…]`, `%w[…]`, `%i[…]`.
    List(Vec<Arg>),
    /// `key: value`, `:key => value`, `"path" => "c#a"`.
    Pair(Box<Arg>, Box<Arg>),
    Bool(bool),
    /// A constant path (`Accounts::Engine`).
    Const(String),
    /// Each other value: a call, a lambda, a hash.
    Other,
}

/// One call of a statement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct DslCall {
    /// The receiver as written (`Rails.application.routes`), cut.
    pub receiver: Option<String>,
    pub method: String,
    pub args: Vec<Arg>,
    pub line: u32,
    /// True when the call has a block.
    pub block: bool,
    /// The first name that the block takes: `|options|`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param: Option<String>,
    /// The index of the call whose block holds this call.
    pub parent: Option<u32>,
    /// The arguments as written, for an `every` of whenever whose first
    /// argument is a literal time (27e, D418): `1.day, at: "4:30 am"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written: Option<String>,
}

/// The calls of one file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct DslFile {
    pub calls: Vec<DslCall>,
    /// True when the tree has an error: only the calls before it count.
    pub partial: bool,
    /// True when the file has more calls than `CALLS`.
    pub over: bool,
}

/// The nodes whose statements are walked as if they were outside them.
fn is_through(kind: &str) -> bool {
    matches!(
        kind,
        "program"
            | "body_statement"
            | "block_body"
            | "if"
            | "unless"
            | "elsif"
            | "else"
            | "then"
            | "begin"
            | "parenthesized_statements"
            | "if_modifier"
            | "unless_modifier"
    )
}

/// The calls of a tree.
pub(super) fn dsl_of(tree: &Tree, source: &str) -> DslFile {
    let limit = first_error(tree).unwrap_or(usize::MAX);
    let mut file = DslFile {
        partial: limit != usize::MAX,
        ..DslFile::default()
    };
    // The nodes to walk, the last one first, with the call that holds
    // them.
    let mut stack: Vec<(Node<'_>, Option<u32>)> = vec![(tree.root_node(), None)];
    while let Some((node, parent)) = stack.pop() {
        if node.start_byte() >= limit {
            continue;
        }
        let mut children: Vec<(Node<'_>, Option<u32>)> = Vec::new();
        if node.kind() == "call" {
            let Some(method) = node.child_by_field_name("method") else {
                continue;
            };
            if file.calls.len() >= CALLS {
                file.over = true;
                break;
            }
            let block = node.child_by_field_name("block");
            let list = node.child_by_field_name("arguments");
            let written = (text(method, source) == "every")
                .then_some(list)
                .flatten()
                .filter(|list| {
                    list.named_child(0)
                        .is_some_and(|first| is_time(first, source))
                })
                .map(|list| cut(text(list, source).trim_matches(['(', ')', ' '])));
            let index = u32::try_from(file.calls.len()).unwrap_or(u32::MAX);
            file.calls.push(DslCall {
                receiver: node
                    .child_by_field_name("receiver")
                    .map(|receiver| cut(text(receiver, source))),
                method: text(method, source).to_owned(),
                args: list.map(|list| arguments(list, source)).unwrap_or_default(),
                line: line_of(node),
                block: block.is_some(),
                param: block.and_then(|block| param(block, source)),
                parent,
                written,
            });
            if let Some(body) = block.and_then(|block| block.child_by_field_name("body")) {
                children.push((body, Some(index)));
            }
        } else if is_through(node.kind()) {
            let mut cursor = node.walk();
            for (at, child) in node.named_children(&mut cursor).enumerate() {
                let condition = node
                    .field_name_for_named_child(u32::try_from(at).unwrap_or(u32::MAX))
                    == Some("condition");
                if !condition {
                    children.push((child, parent));
                }
            }
        }
        stack.extend(children.into_iter().rev());
    }
    file
}

/// The first name between the bars of a block.
fn param(block: Node<'_>, source: &str) -> Option<String> {
    let first = block.child_by_field_name("parameters")?.named_child(0)?;
    (first.kind() == "identifier").then(|| cut(text(first, source)))
}

/// A text of at most `RECEIVER` bytes.
fn cut(written: &str) -> String {
    let mut end = written.len().min(RECEIVER);
    while !written.is_char_boundary(end) {
        end -= 1;
    }
    written[..end].to_owned()
}

/// True for a literal time of whenever: a symbol (`:hour`), a fixed
/// string (`"0 3 * * *"`), a list, or a number with a unit (`1.day`).
fn is_time(node: Node<'_>, source: &str) -> bool {
    match node.kind() {
        "simple_symbol" | "array" | "symbol_array" | "string_array" => true,
        "string" => fixed_text(node, source).is_some(),
        "call" => {
            node.child_by_field_name("arguments").is_none()
                && node
                    .child_by_field_name("receiver")
                    .is_some_and(|number| matches!(number.kind(), "integer" | "float"))
        }
        _ => false,
    }
}

/// The arguments of an argument list.
fn arguments(list: Node<'_>, source: &str) -> Vec<Arg> {
    let mut cursor = list.walk();
    list.named_children(&mut cursor)
        .filter(|node| node.kind() != "comment")
        .map(|node| arg(node, source, 0))
        .collect()
}

/// The text of a string with `…` for each interpolation; `None` for a string
/// with an escape.
fn open_text(string: Node<'_>, source: &str) -> Option<String> {
    let mut cursor = string.walk();
    let mut found = String::new();
    for child in string.named_children(&mut cursor) {
        match child.kind() {
            "string_content" => found.push_str(text(child, source)),
            "interpolation" => found.push(HOLE),
            _ => return None,
        }
    }
    Some(found)
}

/// One argument.
fn arg(node: Node<'_>, source: &str, depth: usize) -> Arg {
    if depth > DEPTH {
        return Arg::Other;
    }
    match node.kind() {
        "simple_symbol" => Arg::Sym(text(node, source).trim_start_matches(':').to_owned()),
        "hash_key_symbol" | "bare_symbol" => Arg::Sym(text(node, source).to_owned()),
        "delimited_symbol" => {
            let inner = text(node, source);
            let plain = inner.len() > 3 && !inner.contains("#{");
            if plain {
                Arg::Sym(inner[2..inner.len() - 1].to_owned())
            } else {
                Arg::Other
            }
        }
        "string" | "bare_string" => match fixed_text(node, source) {
            Some(fixed) => Arg::Str(fixed),
            None => open_text(node, source).map_or(Arg::Other, Arg::Open),
        },
        "true" => Arg::Bool(true),
        "false" => Arg::Bool(false),
        "constant" | "scope_resolution" => {
            constant_path(node, source).map_or(Arg::Other, Arg::Const)
        }
        "array" | "string_array" | "symbol_array" => {
            let mut cursor = node.walk();
            Arg::List(
                node.named_children(&mut cursor)
                    .map(|item| arg(item, source, depth + 1))
                    .collect(),
            )
        }
        "pair" => match (
            node.child_by_field_name("key"),
            node.child_by_field_name("value"),
        ) {
            (Some(key), Some(value)) => Arg::Pair(
                Box::new(arg(key, source, depth + 1)),
                Box::new(arg(value, source, depth + 1)),
            ),
            _ => Arg::Other,
        },
        _ => Arg::Other,
    }
}

#[cfg(test)]
mod tests;
