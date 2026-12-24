use std::collections::HashSet;
use std::ops::Range;

use ikarita_model::{Address, address_of, local_port};
use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::collect::{Collector, member, values};
use super::{PhpFile, fixed_text, line_of, text};

/// One address of a file: its host, whether it reaches a request call, and
/// the line of its text (22a, D582).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FoundAddress {
    pub host: String,
    pub request: bool,
    pub line: u32,
}

/// A local address with a port (27c, D441).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct LocalAddress {
    pub port: u16,
    pub address: String,
    /// The variable that has this address as its default.
    pub variable: Option<String>,
    pub line: u32,
}

/// The most names that one text follows, and its most steps.
pub(super) const NAMES: usize = 4;
pub(super) const STEPS: usize = 64;

/// The methods and the functions that send a request or open an address.
const REQUEST: [&str; 17] = [
    "get",
    "post",
    "put",
    "patch",
    "delete",
    "head",
    "request",
    "send",
    "baseUrl",
    "withBaseUri",
    "requestAsync",
    "getAsync",
    "postAsync",
    "file_get_contents",
    "fopen",
    "curl_init",
    "simplexml_load_file",
];
const REQUEST_CLASSES: [&str; 2] = ["Request", "SoapClient"];

/// True when the code of a file can hold an address. Many files have one only
/// in the comment of their licence: those are not walked again. The comments
/// are in the order of the file.
pub(super) fn has_address(source: &str, comments: &[Range<usize>]) -> bool {
    source.match_indices("://").any(|(at, _)| {
        let next = comments.partition_point(|comment| comment.end <= at);
        comments.get(next).is_none_or(|comment| at < comment.start)
    })
}

/// The name of a function, a method or a class of a call, with no
/// namespace.
pub(super) fn called<'s>(call: Node<'_>, source: &'s str) -> &'s str {
    let name = match call.kind() {
        "function_call_expression" => call.child_by_field_name("function"),
        "object_creation_expression" => call.named_child(0),
        _ => call.child_by_field_name("name"),
    };
    let name = name.map_or("", |name| text(name, source));
    name.rsplit('\\').next().unwrap_or(name)
}

/// The fixed start of an expression, whether it is the whole text, and the
/// string that gave it.
struct Head<'t> {
    start: String,
    complete: bool,
    origin: Node<'t>,
}

/// The fixed start of a string, whether it is the whole string, and the
/// expression that the string starts with.
fn literal<'t>(string: Node<'t>, source: &str) -> (String, bool, Option<Node<'t>>) {
    let mut start = String::new();
    let mut cursor = string.walk();
    for (at, child) in string.named_children(&mut cursor).enumerate() {
        match child.kind() {
            "string_content" => start.push_str(text(child, source)),
            "escape_sequence" => return (start, false, None),
            _ if at == 0 => return (start, false, Some(child)),
            _ => return (start, false, None),
        }
    }
    (start, true, None)
}

struct Finder<'c, 't, 's> {
    collector: &'c Collector<'t>,
    source: &'s str,
}

impl<'t> Finder<'_, 't, '_> {
    fn head(
        &self,
        node: Node<'t>,
        scope: usize,
        names: &mut HashSet<String>,
        steps: usize,
    ) -> Option<Head<'t>> {
        if steps > STEPS {
            return None;
        }
        let next =
            |node: Node<'t>, names: &mut HashSet<String>| self.head(node, scope, names, steps + 1);
        let field = |name: &str| node.child_by_field_name(name);
        let bound = |name: String, names: &mut HashSet<String>| {
            if names.len() >= NAMES || !names.insert(name.clone()) {
                return None;
            }
            let (at, value) = self.collector.binding(&name, scope)?;
            self.head(value, at, names, steps + 1)
        };
        match node.kind() {
            "string" | "encapsed_string" => {
                let (start, complete, inner) = literal(node, self.source);
                match inner {
                    Some(inner) => next(inner, names),
                    None => Some(Head {
                        start,
                        complete,
                        origin: node,
                    }),
                }
            }
            "binary_expression" => match text(field("operator")?, self.source) {
                "." => Some(Head {
                    complete: false,
                    ..next(field("left")?, names)?
                }),
                "??" => next(field("right")?, names),
                _ => None,
            },
            "conditional_expression" => {
                next(field("body").or_else(|| field("alternative"))?, names)
            }
            "parenthesized_expression" => next(node.named_child(0)?, names),
            "variable_name" => bound(text(node, self.source).to_owned(), names),
            "member_access_expression" => {
                (text(field("object")?, self.source) == "$this").then_some(())?;
                bound(member(text(field("name")?, self.source)), names)
            }
            "class_constant_access_expression" => {
                let class = text(node.named_child(0)?, self.source);
                matches!(class, "self" | "static").then_some(())?;
                bound(text(node.named_child(1)?, self.source).to_owned(), names)
            }
            "function_call_expression" => {
                let values = values(node);
                match called(node, self.source) {
                    "env" | "getenv" => next(*values.get(1)?, names),
                    "rtrim" | "ltrim" | "trim" | "strval" => next(*values.first()?, names),
                    "sprintf" => {
                        let (format, _, _) = literal(*values.first()?, self.source);
                        if format.starts_with("%s") {
                            return Some(Head {
                                complete: false,
                                ..next(*values.get(1)?, names)?
                            });
                        }
                        let end = format.find('%').unwrap_or(format.len());
                        Some(Head {
                            complete: end == format.len(),
                            start: format[..end].to_owned(),
                            origin: values[0],
                        })
                    }
                    _ => None,
                }
            }
            // `new Uri('https://…')`.
            "object_creation_expression" => next(*values(node).first()?, names),
            _ => None,
        }
    }
}

/// The values of a call that an address can reach.
fn reached<'t>(call: Node<'t>, source: &str) -> Vec<Node<'t>> {
    let values = values(call);
    match called(call, source) {
        "curl_setopt" => match values.as_slice() {
            [_, option, value] if text(*option, source) == "CURLOPT_URL" => vec![*value],
            _ => Vec::new(),
        },
        "curl_setopt_array" => {
            let Some(list) = values.get(1) else {
                return Vec::new();
            };
            let mut cursor = list.walk();
            list.named_children(&mut cursor)
                .filter(|item| {
                    item.named_child(0)
                        .is_some_and(|key| text(key, source) == "CURLOPT_URL")
                })
                .filter_map(|item| item.named_child(1))
                .collect()
        }
        name if call.kind() == "object_creation_expression" => {
            if REQUEST_CLASSES.contains(&name) {
                values
            } else {
                Vec::new()
            }
        }
        name if REQUEST.contains(&name) => values,
        _ => Vec::new(),
    }
}

/// True for the sample of a skeleton: `config/queue.php` of each Laravel app
/// has `https://sqs.us-east-1.amazonaws.com/your-account-id`.
fn is_sample(address: &str) -> bool {
    address.contains("/your-")
}

/// The addresses of what the walk kept, into the facts of the file.
pub(super) fn addresses(collector: &Collector<'_>, source: &str, file: &mut PhpFile) {
    let finder = Finder { collector, source };
    let mut known: HashSet<usize> = HashSet::new();
    let of_calls = collector.calls.iter().flat_map(|(call, scope)| {
        let values = reached(*call, source).into_iter();
        values.map(|value| (value, *scope))
    });
    for (value, scope) in of_calls.chain(collector.options.iter().copied()) {
        let Some(head) = finder.head(value, scope, &mut HashSet::new(), 0) else {
            continue;
        };
        if let Address::Host(host) = address_of(&head.start, head.complete)
            && !is_sample(&head.start)
        {
            known.insert(head.origin.id());
            file.addresses.push(FoundAddress {
                host,
                request: true,
                line: line_of(head.origin),
            });
        }
    }
    for (string, more) in &collector.strings {
        let (start, complete, _) = literal(*string, source);
        if is_sample(&start) {
            continue;
        }
        match address_of(&start, complete && !more) {
            Address::Host(host) if !known.contains(&string.id()) => {
                file.addresses.push(FoundAddress {
                    host,
                    request: false,
                    line: line_of(*string),
                });
            }
            Address::NotFixed => {
                let line = line_of(*string);
                file.host_dynamic = Some(file.host_dynamic.map_or(line, |first| first.min(line)));
            }
            Address::Host(_) | Address::None => {}
        }
    }
    // One address for each host and request, at its lowest line.
    file.addresses
        .sort_by(|a, b| (&a.host, a.request, a.line).cmp(&(&b.host, b.request, b.line)));
    file.addresses
        .dedup_by(|later, first| later.host == first.host && later.request == first.request);
    locals(collector, source, file);
}

/// The local addresses of the file, with the variable of `env('X', '…')`.
fn locals(collector: &Collector<'_>, source: &str, file: &mut PhpFile) {
    for (string, _) in &collector.strings {
        let Some(address) = fixed_text(*string, source) else {
            continue;
        };
        let Some(port) = local_port(&address) else {
            continue;
        };
        let variable = collector.calls.iter().find_map(|(call, _)| {
            let values = values(*call);
            let is = matches!(called(*call, source), "env" | "getenv")
                && values.get(1).is_some_and(|value| value.id() == string.id());
            is.then(|| fixed_text(values[0], source)).flatten()
        });
        file.locals.push(LocalAddress {
            port,
            address,
            variable,
            line: line_of(*string),
        });
    }
}

#[cfg(test)]
mod tests;
