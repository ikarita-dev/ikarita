//! The addresses of one Go file (22a, D301 to D305): each string literal
//! that is no import and no struct tag; the request calls (`Get`, `Post`,
//! `NewRequest`, `Dial`, …) and the field `BaseURL` of a composite
//! literal, with the head of their values through `+`, `fmt.Sprintf`, a
//! call and the `const`, `var` and `:=` of the same function or file, at
//! most 4 names. Only the host of an address is kept. A `_test.go` file is
//! never read: the reader keeps only the files of a build.

use std::collections::{HashMap, HashSet};

use ikarita_model::{Address, address_of};
use tree_sitter::{Node, Tree};

use crate::literal::string_value;
use crate::parse::line_of;

/// One address of the file.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct GoAddress {
    pub host: String,
    pub request: bool,
    pub line: u32,
}

/// The names of a request call of Go (22a).
const REQUEST: [&str; 8] = [
    "Get",
    "Post",
    "PostForm",
    "Head",
    "NewRequest",
    "NewRequestWithContext",
    "Dial",
    "DialContext",
];

/// The most names that one head follows.
const NAMES: usize = 4;

const FUNCTIONS: [&str; 3] = ["function_declaration", "method_declaration", "func_literal"];

const STRINGS: [&str; 2] = ["interpreted_string_literal", "raw_string_literal"];

/// The head of an expression: its fixed start, whether it is whole, and
/// the start byte of the string that gave it.
struct Head {
    start: String,
    complete: bool,
    origin: usize,
    line: u32,
}

struct Walk<'t> {
    source: &'t str,
    bindings: HashMap<&'t str, Vec<(usize, Node<'t>)>>,
    root: usize,
}

fn text<'t>(node: Node<'_>, source: &'t str) -> &'t str {
    node.utf8_text(source.as_bytes()).unwrap_or_default()
}

/// The fixed start of a format string up to its first verb, and whether
/// it has none.
pub(crate) fn format_start(value: &str) -> (String, bool) {
    let mut start = String::new();
    let mut rest = value;
    while let Some(at) = rest.find('%') {
        start.push_str(&rest[..at]);
        if rest[at..].starts_with("%%") {
            start.push('%');
            rest = &rest[at + 2..];
        } else {
            return (start, false);
        }
    }
    start.push_str(rest);
    (start, true)
}

/// True for a call of `fmt.Sprintf` (or `Sprintf` of another name of the
/// import).
fn is_sprintf(call: Node<'_>, source: &str) -> bool {
    call.child_by_field_name("function").is_some_and(|f| {
        f.kind() == "selector_expression"
            && f.child_by_field_name("field")
                .is_some_and(|field| text(field, source) == "Sprintf")
    })
}

fn arguments(call: Node<'_>) -> Vec<Node<'_>> {
    call.child_by_field_name("arguments")
        .map(|list| {
            let mut cursor = list.walk();
            list.named_children(&mut cursor).collect()
        })
        .unwrap_or_default()
}

impl<'t> Walk<'t> {
    fn binding(&self, at: Node<'t>, name: &str) -> Option<Node<'t>> {
        let found = self.bindings.get(name)?;
        let mut next = Some(at);
        while let Some(node) = next {
            if FUNCTIONS.contains(&node.kind())
                && let Some((_, value)) = found.iter().find(|(scope, _)| *scope == node.id())
            {
                return Some(*value);
            }
            next = node.parent();
        }
        found
            .iter()
            .find(|(scope, _)| *scope == self.root)
            .map(|(_, value)| *value)
    }

    fn head(&self, node: Node<'t>, names: &mut HashSet<&'t str>) -> Option<Head> {
        match node.kind() {
            kind if STRINGS.contains(&kind) => Some(Head {
                start: string_value(text(node, self.source))?,
                complete: true,
                origin: node.start_byte(),
                line: line_of(node.start_position().row),
            }),
            "binary_expression" => {
                let operator = node.child_by_field_name("operator")?;
                if text(operator, self.source) != "+" {
                    return None;
                }
                let mut head = self.head(node.child_by_field_name("left")?, names)?;
                head.complete = false;
                Some(head)
            }
            "call_expression" => {
                let list = arguments(node);
                if is_sprintf(node, self.source) {
                    let format = list.first()?;
                    let value = string_value(text(*format, self.source))?;
                    let (start, complete) = format_start(&value);
                    if start.is_empty() && !complete {
                        let mut head = self.head(*list.get(1)?, names)?;
                        head.complete = false;
                        return Some(head);
                    }
                    return Some(Head {
                        start,
                        complete,
                        origin: format.start_byte(),
                        line: line_of(format.start_position().row),
                    });
                }
                if let Some(head) = list.first().and_then(|first| self.head(*first, names)) {
                    return Some(head);
                }
                let function = node.child_by_field_name("function")?;
                (function.kind() == "selector_expression")
                    .then(|| function.child_by_field_name("operand"))
                    .flatten()
                    .and_then(|operand| self.head(operand, names))
            }
            "parenthesized_expression" | "unary_expression" => {
                self.head(node.named_child(0)?, names)
            }
            "identifier" => {
                let name = text(node, self.source);
                if names.len() >= NAMES || !names.insert(name) {
                    return None;
                }
                self.head(self.binding(node, name)?, names)
            }
            _ => None,
        }
    }
}

/// The addresses of a tree with no error, and the first line of a string
/// whose host is not a fixed text.
pub(crate) fn addresses(tree: &Tree, source: &str) -> (Vec<GoAddress>, Option<u32>) {
    let root = tree.root_node();
    let mut walk = Walk {
        source,
        bindings: HashMap::new(),
        root: root.id(),
    };
    let mut strings = Vec::new();
    let mut requests: Vec<Node<'_>> = Vec::new();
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
        let scope = scopes.last().map_or(walk.root, |(_, id)| *id);
        match node.kind() {
            kind if FUNCTIONS.contains(&kind) => scopes.push((node.end_byte(), node.id())),
            kind if STRINGS.contains(&kind) => {
                let parent = node.parent().map(|p| p.kind());
                let tag = node
                    .parent()
                    .and_then(|p| p.child_by_field_name("tag"))
                    .is_some_and(|tag| tag.id() == node.id());
                if parent != Some("import_spec") && !tag {
                    strings.push(node);
                }
            }
            "const_spec" | "var_spec" | "short_var_declaration" => {
                let (left, right) = match node.kind() {
                    "short_var_declaration" => ("left", "right"),
                    _ => ("name", "value"),
                };
                let names: Vec<Node<'_>> = node
                    .children_by_field_name(left, &mut node.walk())
                    .flat_map(|n| {
                        if n.kind() == "expression_list" {
                            let mut c = n.walk();
                            n.named_children(&mut c).collect::<Vec<_>>()
                        } else {
                            vec![n]
                        }
                    })
                    .collect();
                let values: Vec<Node<'_>> = node
                    .child_by_field_name(right)
                    .map(|list| {
                        let mut c = list.walk();
                        list.named_children(&mut c).collect()
                    })
                    .unwrap_or_default();
                if let ([name], [value]) = (names.as_slice(), values.as_slice()) {
                    walk.bindings
                        .entry(text(*name, source))
                        .or_default()
                        .push((scope, *value));
                }
            }
            "call_expression" | "keyed_element" => requests.push(node),
            _ => {}
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return finish(&walk, &strings, &requests);
            }
        }
    }
}

/// The values that a request call or a `BaseURL` field passes on.
fn request_values<'t>(node: Node<'t>, source: &str) -> Vec<Node<'t>> {
    if node.kind() == "keyed_element" {
        let mut cursor = node.walk();
        // A key and a value can each be in a `literal_element`.
        let parts: Vec<Node<'_>> = node
            .named_children(&mut cursor)
            .map(|part| {
                if part.kind() == "literal_element" {
                    part.named_child(0).unwrap_or(part)
                } else {
                    part
                }
            })
            .collect();
        return match parts.as_slice() {
            [key, value] if text(*key, source) == "BaseURL" => vec![*value],
            _ => Vec::new(),
        };
    }
    let name = node
        .child_by_field_name("function")
        .and_then(|f| match f.kind() {
            "identifier" => Some(f),
            "selector_expression" => f.child_by_field_name("field"),
            _ => None,
        });
    if name.is_some_and(|name| REQUEST.contains(&text(name, source))) {
        arguments(node)
    } else {
        Vec::new()
    }
}

fn finish(
    walk: &Walk<'_>,
    strings: &[Node<'_>],
    requests: &[Node<'_>],
) -> (Vec<GoAddress>, Option<u32>) {
    let mut found = Vec::new();
    let mut reached = HashSet::new();
    for value in requests
        .iter()
        .flat_map(|node| request_values(*node, walk.source))
    {
        let Some(head) = walk.head(value, &mut HashSet::new()) else {
            continue;
        };
        if let Address::Host(host) = address_of(&head.start, head.complete) {
            reached.insert(head.origin);
            found.push(GoAddress {
                host,
                request: true,
                line: head.line,
            });
        }
    }
    let mut dynamic: Option<u32> = None;
    for node in strings {
        let Some(value) = string_value(text(*node, walk.source)) else {
            continue;
        };
        let format = node
            .parent()
            .and_then(|list| list.parent())
            .is_some_and(|call| call.kind() == "call_expression" && is_sprintf(call, walk.source))
            && node.prev_named_sibling().is_none();
        let (start, complete) = if format {
            format_start(&value)
        } else {
            (value, true)
        };
        let line = line_of(node.start_position().row);
        match address_of(&start, complete) {
            Address::Host(host) if !reached.contains(&node.start_byte()) => {
                found.push(GoAddress {
                    host,
                    request: false,
                    line,
                });
            }
            Address::NotFixed => {
                dynamic = Some(dynamic.map_or(line, |first| first.min(line)));
            }
            _ => {}
        }
    }
    (found, dynamic)
}

#[cfg(test)]
mod tests;
