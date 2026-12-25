//! The addresses and the path calls of one file (22a, 22c): the walk of
//! `parse` gives each node to `Collector::node`, which keeps the strings,
//! the calls and the bindings of the file; `finish` finds the head of each
//! argument of a request call (the request rule, D305) and gives the
//! facts. Only the host of an address is kept, and only the literal start
//! of a path.

use std::collections::{HashMap, HashSet};

use ikarita_model::{Address, address_of};
use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use crate::parse::{JsFile, fixed_text, line_of, text};

/// One address of the file: its host, whether it reaches a request call,
/// and the line of its string (or the variable that a request call reads,
/// 22a).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FoundAddress {
    pub host: String,
    pub request: bool,
    pub variable: Option<String>,
    pub line: u32,
}

/// One request call with a path of the own site (22c).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PathCall {
    pub path: String,
    pub open: bool,
    /// The method in capitals, `None` when it is not a literal (D482).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    pub line: u32,
}

/// The method names of a call such as `axios.post` (22c, D482).
const METHODS: [&str; 6] = ["get", "post", "put", "patch", "delete", "head"];

/// The hook of SWR, whose first argument is the path that it asks.
const SWR: &str = "useSWR";

/// The method of a request call with a path (22c, D482): the name of the
/// call (`axios.post`), else the literal `method` of its options, else
/// `GET` when it has no options or options with no `method`. `None` for
/// options or a method that are not a literal.
fn method_of(name: Option<&str>, arguments: Node<'_>, source: &str) -> Option<String> {
    if let Some(name) = name.filter(|name| METHODS.contains(name)) {
        return Some(name.to_ascii_uppercase());
    }
    if name == Some("del") {
        return Some("DELETE".to_owned());
    }
    // The second argument is the function that asks.
    if name.is_some_and(|name| name.starts_with(SWR)) {
        return (name == Some(SWR)).then(|| "GET".to_owned());
    }
    let mut cursor = arguments.walk();
    let Some(options) = arguments.named_children(&mut cursor).nth(1) else {
        return Some("GET".to_owned());
    };
    if options.kind() != "object" {
        return None;
    }
    let mut cursor = options.walk();
    let mut method = Some("GET".to_owned());
    for item in options.named_children(&mut cursor) {
        match item.kind() {
            "pair" => {
                let key = item.child_by_field_name("key").map(|k| text(k, source));
                if key.map(|k| k.trim_matches(['"', '\''])) == Some("method") {
                    method = item
                        .child_by_field_name("value")
                        .filter(|v| v.kind() == "string")
                        .map(|v| {
                            text(v, source)
                                .trim_matches(['"', '\''])
                                .to_ascii_uppercase()
                        });
                }
            }
            "spread_element" => method = None,
            "shorthand_property_identifier" if text(item, source) == "method" => method = None,
            _ => {}
        }
    }
    method
}

/// The most names that one head follows (22a, "A binding").
pub(crate) const NAMES: usize = 4;

/// The names of a request call (22a, "A request call").
const REQUEST: [&str; 14] = [
    "fetch", "$fetch", "ofetch", "axios", "ky", "got", "request", "get", "post", "put", "patch",
    "delete", "del", "head",
];

/// The kinds of a node that is a function: a scope of bindings.
pub(crate) const FUNCTIONS: [&str; 6] = [
    "function_declaration",
    "function_expression",
    "arrow_function",
    "method_definition",
    "generator_function_declaration",
    "generator_function",
];

/// The keys of the option of a client (22a).
const BASE_KEYS: [&str; 3] = ["baseURL", "baseUrl", "base_url"];

/// The head of an expression: its fixed start, whether the expression
/// is that text and nothing more, and the string that gave it.
#[derive(Clone, Debug)]
pub(crate) struct Head<'t> {
    start: String,
    complete: bool,
    origin: Option<Node<'t>>,
    variable: Option<String>,
}

/// What the walk keeps of one file.
#[derive(Default)]
pub(crate) struct Collector<'t> {
    strings: Vec<Node<'t>>,
    pub(crate) calls: Vec<Node<'t>>,
    pub(crate) bindings: HashMap<&'t str, Vec<(usize, Node<'t>)>>,
    /// The functions that hold the node of the walk: (end byte, id).
    scopes: Vec<(usize, usize)>,
    pub(crate) root: usize,
}

/// True for a name of a request call.
fn is_request_name(name: &str) -> bool {
    REQUEST.contains(&name)
        || name.starts_with(SWR)
        || name
            .strip_prefix("fetch")
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_uppercase()))
}

/// True when a string is the module of an import, a value of JSX or a
/// type: no address there counts (22a, "Where a string does not count").
fn is_left_out(node: Node<'_>, source: &str) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    match parent.kind() {
        "import_statement" | "export_statement" | "jsx_attribute" | "literal_type" => true,
        "jsx_expression" => parent.parent().is_some_and(|p| p.kind() == "jsx_attribute"),
        "arguments" => parent.parent().is_some_and(|call| {
            call.kind() == "call_expression"
                && call.child_by_field_name("function").is_some_and(|f| {
                    f.kind() == "import"
                        || (f.kind() == "identifier" && text(f, source) == "require")
                })
        }),
        _ => false,
    }
}

impl<'t> Collector<'t> {
    pub(crate) fn new(root: Node<'t>) -> Self {
        Collector {
            root: root.id(),
            ..Collector::default()
        }
    }

    /// Keeps what one node of the walk gives.
    pub(crate) fn node(&mut self, node: Node<'t>, source: &'t str) {
        while self
            .scopes
            .last()
            .is_some_and(|(end, _)| *end <= node.start_byte())
        {
            self.scopes.pop();
        }
        match node.kind() {
            "string" | "template_string" if !is_left_out(node, source) => self.strings.push(node),
            "call_expression" | "new_expression" => self.calls.push(node),
            "variable_declarator" => {
                if let (Some(name), Some(value)) = (
                    node.child_by_field_name("name"),
                    node.child_by_field_name("value"),
                ) && name.kind() == "identifier"
                {
                    let scope = self.scopes.last().map_or(self.root, |(_, id)| *id);
                    self.bindings
                        .entry(text(name, source))
                        .or_default()
                        .push((scope, value));
                }
            }
            kind if FUNCTIONS.contains(&kind) => self.scopes.push((node.end_byte(), node.id())),
            _ => {}
        }
    }

    /// The heads of the arguments of the request calls and of the options
    /// of a client, with the line of the call; the first argument of a
    /// request call is also a path.
    fn requests(&self, source: &'t str) -> (Vec<(Head<'t>, u32)>, Vec<PathCall>) {
        let mut heads = Vec::new();
        let mut paths = Vec::new();
        for call in &self.calls {
            let Some(arguments) = call.child_by_field_name("arguments") else {
                continue;
            };
            let name = match call.kind() {
                "new_expression" => None,
                _ => call
                    .child_by_field_name("function")
                    .and_then(|f| match f.kind() {
                        "identifier" => Some(text(f, source)),
                        "member_expression" => {
                            f.child_by_field_name("property").map(|p| text(p, source))
                        }
                        _ => None,
                    }),
            };
            let request = match call.kind() {
                "new_expression" => call.child_by_field_name("constructor").is_some_and(|c| {
                    matches!(text(c, source), "Request" | "WebSocket" | "EventSource")
                }),
                _ => call
                    .child_by_field_name("function")
                    .is_some_and(|f| match f.kind() {
                        "identifier" => is_request_name(text(f, source)),
                        "member_expression" => f
                            .child_by_field_name("property")
                            .is_some_and(|p| is_request_name(text(p, source))),
                        _ => false,
                    }),
            };
            let mut cursor = arguments.walk();
            for (index, argument) in arguments.named_children(&mut cursor).enumerate() {
                if argument.kind() == "object" {
                    heads.extend(
                        self.base_options(argument, source)
                            .map(|h| (h, line_of(*call))),
                    );
                }
                if !request {
                    continue;
                }
                let Some(head) = self.head(argument, source, &mut HashSet::new()) else {
                    continue;
                };
                if index == 0 && head.start.starts_with('/') && !head.start.starts_with("//") {
                    let end = head.start.find(['?', '#']);
                    paths.push(PathCall {
                        path: head.start[..end.unwrap_or(head.start.len())].to_owned(),
                        open: end.is_none() && !head.complete,
                        method: method_of(name, arguments, source),
                        line: line_of(*call),
                    });
                }
                heads.push((head, line_of(*call)));
            }
        }
        (heads, paths)
    }

    /// The heads of `baseURL`, `baseUrl` and `base_url` of an object.
    fn base_options(&self, object: Node<'t>, source: &'t str) -> impl Iterator<Item = Head<'t>> {
        let mut cursor = object.walk();
        let values: Vec<Node<'t>> = object
            .named_children(&mut cursor)
            .filter_map(|item| match item.kind() {
                "pair" => {
                    let key = item.child_by_field_name("key")?;
                    let name =
                        fixed_text(key, source).unwrap_or_else(|| text(key, source).to_owned());
                    BASE_KEYS
                        .contains(&name.as_str())
                        .then(|| item.child_by_field_name("value"))?
                }
                "shorthand_property_identifier" => {
                    BASE_KEYS.contains(&text(item, source)).then_some(item)
                }
                _ => None,
            })
            .collect();
        values
            .into_iter()
            .filter_map(move |value| self.head(value, source, &mut HashSet::new()))
    }

    /// The addresses, the path calls and the first string whose host is
    /// not a fixed text, into the facts of the file.
    pub(crate) fn finish(self, source: &'t str, file: &mut JsFile) {
        self.routes(source, file);
        let (heads, paths) = self.requests(source);
        let mut reached: HashSet<usize> = HashSet::new();
        for (head, line) in heads {
            if let Some(variable) = head.variable {
                file.addresses.push(FoundAddress {
                    host: String::new(),
                    request: true,
                    variable: Some(variable),
                    line,
                });
                continue;
            }
            let Some(origin) = head.origin else {
                continue;
            };
            if let Address::Host(host) = address_of(&head.start, head.complete) {
                reached.insert(origin.id());
                file.addresses.push(FoundAddress {
                    host,
                    request: true,
                    variable: None,
                    line: line_of(origin),
                });
            }
        }
        for string in &self.strings {
            let Some(head) = head::literal_start(*string, source) else {
                continue;
            };
            match address_of(&head.0, head.1) {
                Address::Host(host) if !reached.contains(&string.id()) => {
                    file.addresses.push(FoundAddress {
                        host,
                        request: false,
                        variable: None,
                        line: line_of(*string),
                    });
                }
                Address::NotFixed => {
                    file.host_dynamic.get_or_insert(line_of(*string));
                }
                _ => {}
            }
        }
        file.path_calls = paths;
    }
}

mod head;
mod route;

pub(crate) use route::{Passes, RouteCall, is_whole};

#[cfg(test)]
mod tests;
