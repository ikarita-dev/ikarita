//! The addresses of one Ruby file (22a, the address rule; 27e, "Services
//! by address"; D419). A second walk of the tree, only for a file whose
//! text holds `://`, keeps its strings, its calls and its bindings; then
//! the head of each argument of a request call and of each option of a
//! client says which address the call reaches. Only the host is kept.

use std::collections::{HashMap, HashSet};

use ikarita_model::{Address, address_of};
use serde::{Deserialize, Serialize};
use tree_sitter::{Node, Tree};

use super::{RbFile, line_of, text};

/// One address of the file: its host, whether it reaches a request call,
/// and the line of its string.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FoundAddress {
    pub host: String,
    pub request: bool,
    pub line: u32,
}

/// The most names that one head follows (22a, "A binding").
const NAMES: usize = 4;
/// The most steps of one head: a deep expression gives no head.
const STEPS: usize = 64;

/// The request names with any receiver (22a, 27e), and each name that
/// starts with `fetch_`, as the Rust names (D473).
const REQUEST: [&str; 9] = [
    "get",
    "post",
    "put",
    "patch",
    "delete",
    "head",
    "request",
    "get_response",
    "post_form",
];

/// The request classes of `Net::HTTP` whose `new` is a request (27e;
/// `Head` too, D473).
const REQUEST_CLASSES: [&str; 6] = ["Get", "Post", "Put", "Patch", "Delete", "Head"];

/// The keys of the option of a client (27e): `Faraday.new(url: …)`.
/// `url:` counts only in a call of `new`: in another call it is often an
/// address that a service opens, such as the TwiML of a phone call
/// (D475).
const BASE_KEYS: [&str; 3] = ["url", "base_url", "base_uri"];

/// The head of an expression: its fixed start, whether the expression is
/// that text and nothing more, and the string that gave it.
struct Head<'t> {
    start: String,
    complete: bool,
    origin: Node<'t>,
}

/// What the walk keeps of one file.
#[derive(Default)]
struct Collector<'t> {
    strings: Vec<Node<'t>>,
    /// Each call with the scope that holds it.
    calls: Vec<(Node<'t>, usize)>,
    /// The values of each name, with their scope: a method, or 0 for the
    /// file. A constant is always of the file.
    bindings: HashMap<&'t str, Vec<(usize, Node<'t>)>>,
}

/// The receiver as written, without a leading `::`.
fn receiver<'s>(call: Node<'_>, source: &'s str) -> Option<&'s str> {
    call.child_by_field_name("receiver")
        .map(|r| text(r, source).trim_start_matches("::"))
}

/// True for a request call (22a, 27e).
fn is_request(call: Node<'_>, source: &str) -> bool {
    let Some(method) = call.child_by_field_name("method") else {
        return false;
    };
    let name = text(method, source);
    let on = receiver(call, source);
    REQUEST.contains(&name)
        || name.starts_with("fetch_")
        || (name == "start" && on == Some("Net::HTTP"))
        || (name == "open" && on == Some("URI"))
        || (name == "new"
            && on
                .and_then(|on| on.strip_prefix("Net::HTTP::"))
                .is_some_and(|class| REQUEST_CLASSES.contains(&class)))
}

/// The positional arguments of a call.
fn positional<'t>(call: Node<'t>) -> Vec<Node<'t>> {
    let Some(list) = call.child_by_field_name("arguments") else {
        return Vec::new();
    };
    let mut cursor = list.walk();
    list.named_children(&mut cursor)
        .filter(|node| {
            !matches!(
                node.kind(),
                "pair" | "block_argument" | "splat_argument" | "hash_splat_argument" | "comment"
            )
        })
        .collect()
}

/// The values of the keys `url:`, `base_url:` and `base_uri:` of a call.
fn base_options<'t>(call: Node<'t>, source: &str) -> Vec<Node<'t>> {
    let new = call
        .child_by_field_name("method")
        .is_some_and(|method| text(method, source) == "new");
    let Some(list) = call.child_by_field_name("arguments") else {
        return Vec::new();
    };
    let mut cursor = list.walk();
    list.named_children(&mut cursor)
        .filter(|node| node.kind() == "pair")
        .filter_map(|pair| {
            let key = pair.child_by_field_name("key")?;
            let name = text(key, source)
                .trim_start_matches(':')
                .trim_end_matches(':');
            (BASE_KEYS.contains(&name) && (new || name != "url"))
                .then(|| pair.child_by_field_name("value"))?
        })
        .collect()
}

/// The fixed start of a string, and whether the string is that text.
fn literal<'t>(string: Node<'t>, source: &str) -> (String, bool, Option<Node<'t>>) {
    let mut start = String::new();
    let mut cursor = string.walk();
    for (at, child) in string.named_children(&mut cursor).enumerate() {
        match child.kind() {
            "string_content" => start.push_str(text(child, source)),
            "interpolation" if at == 0 => return (start, false, child.named_child(0)),
            _ => return (start, false, None),
        }
    }
    (start, true, None)
}

impl<'t> Collector<'t> {
    fn binding(&self, name: &str, scope: usize) -> Option<(usize, Node<'t>)> {
        let list = self.bindings.get(name)?;
        list.iter()
            .find(|(at, _)| *at == scope)
            .or_else(|| list.iter().find(|(at, _)| *at == 0))
            .copied()
    }

    /// The head of an expression in a scope (22a, "Its head").
    fn head(
        &self,
        node: Node<'t>,
        scope: usize,
        source: &'t str,
        names: &mut HashSet<&'t str>,
        steps: usize,
    ) -> Option<Head<'t>> {
        if steps > STEPS {
            return None;
        }
        let next = |node: Node<'t>, names: &mut HashSet<&'t str>| {
            self.head(node, scope, source, names, steps + 1)
        };
        match node.kind() {
            "string" => {
                let (start, complete, inner) = literal(node, source);
                match inner {
                    Some(inner) if start.is_empty() => next(inner, names),
                    _ => Some(Head {
                        start,
                        complete,
                        origin: node,
                    }),
                }
            }
            "binary" => {
                let operator = node
                    .child_by_field_name("operator")
                    .map(|o| text(o, source));
                match operator {
                    Some("+") => next(node.child_by_field_name("left")?, names),
                    Some("||" | "or") => next(node.child_by_field_name("right")?, names),
                    _ => None,
                }
            }
            "parenthesized_statements" => next(node.named_child(0)?, names),
            "call" => {
                let method = node.child_by_field_name("method").map(|m| text(m, source));
                let on = node.child_by_field_name("receiver");
                let arguments = positional(node);
                match on {
                    // `ENV.fetch("NAME", default)`: the default (D472).
                    Some(on) if text(on, source) == "ENV" && method == Some("fetch") => {
                        next(*arguments.get(1)?, names)
                    }
                    None => next(*arguments.first()?, names),
                    Some(on)
                        if matches!(on.kind(), "constant" | "scope_resolution")
                            && !arguments.is_empty() =>
                    {
                        next(arguments[0], names)
                    }
                    Some(on) => next(on, names),
                }
            }
            "identifier" | "constant" => {
                let name = text(node, source);
                if names.len() >= NAMES || !names.insert(name) {
                    return None;
                }
                let (at, value) = self.binding(name, scope)?;
                self.head(value, at, source, names, steps + 1)
            }
            _ => None,
        }
    }
}

/// The addresses of a tree, into the facts of the file.
pub(super) fn addresses(tree: &Tree, source: &str, file: &mut RbFile) {
    if !source.contains("://") {
        return;
    }
    let mut collector = Collector::default();
    // The methods around the node of the walk: (end byte, id).
    let mut scopes: Vec<(usize, usize)> = Vec::new();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        while scopes
            .last()
            .is_some_and(|(end, _)| *end <= node.start_byte())
        {
            scopes.pop();
        }
        let scope = scopes.last().map_or(0, |(_, id)| *id);
        match node.kind() {
            "string" => collector.strings.push(node),
            "call" => collector.calls.push((node, scope)),
            "method" | "singleton_method" => scopes.push((node.end_byte(), node.id())),
            "assignment" | "optional_parameter" | "keyword_parameter" => {
                let (name, value) = match node.kind() {
                    "assignment" => (
                        node.child_by_field_name("left"),
                        node.child_by_field_name("right"),
                    ),
                    _ => (
                        node.child_by_field_name("name"),
                        node.child_by_field_name("value"),
                    ),
                };
                if let (Some(name), Some(value)) = (name, value) {
                    let at = match name.kind() {
                        "constant" => Some(0),
                        "identifier" => Some(scope),
                        _ => None,
                    };
                    if let Some(at) = at {
                        collector
                            .bindings
                            .entry(text(name, source))
                            .or_default()
                            .push((at, value));
                    }
                }
            }
            _ => {}
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                finish(&collector, source, file);
                return;
            }
        }
    }
}

/// The facts of what the walk kept.
fn finish(collector: &Collector<'_>, source: &str, file: &mut RbFile) {
    let mut reached: HashSet<usize> = HashSet::new();
    for (call, scope) in &collector.calls {
        let mut values = base_options(*call, source);
        let method = call.child_by_field_name("method").map(|m| text(m, source));
        if is_request(*call, source) {
            values.extend(positional(*call));
        } else if method == Some("base_uri") {
            values.extend(positional(*call).first());
        }
        for value in values {
            let Some(head) = collector.head(value, *scope, source, &mut HashSet::new(), 0) else {
                continue;
            };
            if let Address::Host(host) = address_of(&head.start, head.complete) {
                reached.insert(head.origin.id());
                file.addresses.push(FoundAddress {
                    host,
                    request: true,
                    line: line_of(head.origin),
                });
            }
        }
    }
    for string in &collector.strings {
        let (start, complete, _) = literal(*string, source);
        match address_of(&start, complete) {
            Address::Host(host) if !reached.contains(&string.id()) => {
                file.addresses.push(FoundAddress {
                    host,
                    request: false,
                    line: line_of(*string),
                });
            }
            Address::NotFixed => {
                let line = line_of(*string);
                if file.host_dynamic.is_none_or(|first| line < first) {
                    file.host_dynamic = Some(line);
                }
            }
            _ => {}
        }
    }
    // One address for each host and request, at its lowest line.
    file.addresses
        .sort_by(|a, b| (&a.host, a.request, a.line).cmp(&(&b.host, b.request, b.line)));
    file.addresses
        .dedup_by(|later, first| later.host == first.host && later.request == first.request);
}

#[cfg(test)]
mod tests;
