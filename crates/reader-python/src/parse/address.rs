use std::collections::HashSet;

use ikarita_model::{Address, address_of, local_port};
use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::collect::{Collector, Piece, pieces};
use super::names::Names;
use super::{PyFile, arguments, bare, children, fixed_text, line_of, text};

/// One address of a file: its host, whether it reaches a request call, and
/// the line of its text (22a, D636).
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

/// What a file says about addresses.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Addresses {
    pub found: Vec<FoundAddress>,
    pub locals: Vec<LocalAddress>,
    /// The names of other files that a request uses as its address:
    /// `shop.config.settings.api_url`, each with its line.
    pub named: Vec<(String, u32)>,
    /// The first address whose host is not a fixed text.
    pub open: Option<u32>,
}

/// The most names that one text follows, and its most steps.
pub(super) const NAMES: usize = 4;
pub(super) const STEPS: usize = 64;
/// The most names of other files in one file.
const OUTSIDE: usize = 1_000;

/// The functions that send a request or open an address.
const REQUEST: [&str; 13] = [
    "get",
    "post",
    "put",
    "patch",
    "delete",
    "head",
    "request",
    "stream",
    "urlopen",
    "urlretrieve",
    "Request",
    "ws_connect",
    "connect",
];
/// The arguments of any call that take the address of a service.
const OPTIONS: [&str; 5] = [
    "base_url",
    "api_base",
    "endpoint_url",
    "server_url",
    "webhook_url",
];
/// The packages that send requests.
const CLIENTS: [&str; 8] = [
    "requests",
    "httpx",
    "aiohttp",
    "urllib",
    "urllib3",
    "websockets",
    "websocket",
    "niquests",
];

/// True for a package that sends requests.
pub(super) fn is_client(module: &str) -> bool {
    let first = module.split('.').next().unwrap_or(module);
    CLIENTS.contains(&first)
}

/// The default of `os.getenv("X", "https://…")`, and of `config` and `env`.
pub(super) fn default<'t>(
    collector: &Collector<'t, '_>,
    names: &Names,
    call: Node<'t>,
) -> Option<(Node<'t>, Node<'t>)> {
    let source = collector.source;
    let function = call.child_by_field_name("function")?;
    let full = names.full(function, source).unwrap_or_default();
    let object = full.split('.').next().unwrap_or_default();
    let reads = matches!(full.as_str(), "os.getenv" | "os.environ.get")
        || matches!(object, "env" | "config" | "decouple");
    let given = arguments(call, source);
    let name = given.plain.first().copied()?;
    let value = given.at(1, &["default"]).filter(|_| reads)?;
    Some((name, value))
}

/// The fixed start of an expression, whether it is the whole text, and the
/// string that gave it.
struct Head<'t> {
    start: String,
    complete: bool,
    origin: Node<'t>,
}

struct Finder<'c, 't, 's> {
    collector: &'c Collector<'t, 's>,
    names: &'c Names,
    /// A name that another file gives.
    outside: Option<(String, u32)>,
}

impl<'t> Finder<'_, 't, '_> {
    fn open(&mut self, node: Node<'t>, scope: usize, trail: &mut Trail) -> Option<Head<'t>> {
        let head = self.head(node, scope, trail)?;
        Some(Head {
            complete: false,
            ..head
        })
    }

    fn head(&mut self, node: Node<'t>, scope: usize, trail: &mut Trail) -> Option<Head<'t>> {
        trail.steps += 1;
        if trail.steps > STEPS {
            return None;
        }
        let source = self.collector.source;
        let node = bare(node);
        let field = |name: &str| node.child_by_field_name(name);
        match node.kind() {
            "string" | "concatenated_string" => {
                let pieces = pieces(node, source)?;
                let mut start = String::new();
                for (at, piece) in pieces.iter().enumerate() {
                    match piece {
                        Piece::Text(text) => start.push_str(text),
                        Piece::Value(value) if at == 0 => {
                            return self.open(*value, scope, trail);
                        }
                        Piece::Value(_) => {
                            return Some(Head {
                                start,
                                complete: false,
                                origin: node,
                            });
                        }
                    }
                }
                Some(Head {
                    start,
                    complete: true,
                    origin: node,
                })
            }
            "binary_operator" => {
                let left = field("left")?;
                match text(field("operator")?, source) {
                    "+" | "/" => self.open(left, scope, trail),
                    // `"%s/v1" % BASE`
                    "%" => {
                        let format = fixed_text(left, source)?;
                        let right = bare(field("right")?);
                        let first = match right.kind() {
                            "tuple" => children(right).first().copied()?,
                            _ => right,
                        };
                        self.template(left, &format, '%', first, scope, trail)
                    }
                    _ => None,
                }
            }
            // `x or "https://…"`: the default.
            "boolean_operator" => {
                let (left, right) = (field("left")?, field("right")?);
                self.head(left, scope, trail)
                    .or_else(|| self.head(right, scope, trail))
            }
            "conditional_expression" => {
                let list = children(node);
                let (yes, no) = (list.first().copied()?, list.get(2).copied()?);
                self.head(yes, scope, trail)
                    .or_else(|| self.head(no, scope, trail))
            }
            "identifier" | "attribute" => {
                let name = text(node, source);
                if trail.names.len() >= NAMES || !trail.names.insert(name.to_owned()) {
                    return None;
                }
                if let Some((at, value)) = self.collector.value(name, scope) {
                    return self.head(value, at, trail);
                }
                let full = self.names.full(node, source)?;
                if full != name || name.contains('.') {
                    self.outside.get_or_insert((full, line_of(node)));
                }
                None
            }
            "call" => self.of_call(node, scope, trail),
            _ => None,
        }
    }

    /// A text with a place for a value at its start: `"{}/v1"`.
    fn template(
        &mut self,
        node: Node<'t>,
        format: &str,
        sign: char,
        first: Node<'t>,
        scope: usize,
        trail: &mut Trail,
    ) -> Option<Head<'t>> {
        if format.starts_with(sign) {
            return self.open(first, scope, trail);
        }
        let end = format.find(sign).unwrap_or(format.len());
        Some(Head {
            start: format[..end].to_owned(),
            complete: end == format.len(),
            origin: node,
        })
    }

    fn of_call(&mut self, node: Node<'t>, scope: usize, trail: &mut Trail) -> Option<Head<'t>> {
        let source = self.collector.source;
        if let Some((_, value)) = default(self.collector, self.names, node) {
            return self.head(value, scope, trail);
        }
        let given = arguments(node, source);
        let object = || {
            let function = node.child_by_field_name("function")?;
            function.child_by_field_name("object")
        };
        match self.collector.called(node) {
            "urljoin" => self.open(*given.plain.first()?, scope, trail),
            "URL" | "Url" | "HttpUrl" | "str" => self.head(*given.plain.first()?, scope, trail),
            "strip" | "rstrip" | "lstrip" | "removesuffix" => self.head(object()?, scope, trail),
            "format" => {
                let object = object()?;
                let format = fixed_text(object, source)?;
                let first = given
                    .plain
                    .first()
                    .copied()
                    .or_else(|| given.named.first().map(|(_, value)| *value))?;
                self.template(object, &format, '{', first, scope, trail)
            }
            _ => None,
        }
    }
}

/// The names that a text followed, and its steps.
#[derive(Default)]
struct Trail {
    names: HashSet<String>,
    steps: usize,
}

/// True for a sample: `https://hooks.acme.dev/your-key` (D659).
fn is_sample(address: &str) -> bool {
    address.contains("/your-") || address.contains("/your_")
}

/// The addresses of what the walk kept.
pub(super) fn addresses(collector: &Collector<'_, '_>, names: &Names, file: &mut PyFile) {
    let source = collector.source;
    let mut out = Addresses::default();
    let mut known: HashSet<usize> = HashSet::new();
    for (call, scope) in &collector.calls {
        let given = arguments(*call, source);
        let mut values = Vec::new();
        if REQUEST.contains(&collector.called(*call)) {
            values.extend(given.plain.iter().take(3).copied());
            values.extend(given.of(&["url", "uri"]));
        }
        let options = given.named.iter();
        values.extend(
            options
                .filter(|(name, _)| OPTIONS.contains(name))
                .map(|(_, value)| *value),
        );
        for value in values {
            let mut finder = Finder {
                collector,
                names,
                outside: None,
            };
            let Some(head) = finder.head(value, *scope, &mut Trail::default()) else {
                if out.named.len() < OUTSIDE {
                    out.named.extend(finder.outside);
                }
                continue;
            };
            if let Address::Host(host) = address_of(&head.start, head.complete)
                && !is_sample(&head.start)
            {
                known.insert(head.origin.id());
                out.found.push(FoundAddress {
                    host,
                    request: true,
                    line: line_of(head.origin),
                });
            }
        }
    }
    for (string, more) in &collector.strings {
        let Some(pieces) = pieces(*string, source) else {
            continue;
        };
        let Some(Piece::Text(start)) = pieces.first() else {
            continue;
        };
        if !start.contains("://") || is_sample(start) {
            continue;
        }
        match address_of(start, pieces.len() == 1 && !more) {
            Address::Host(host) if !known.contains(&string.id()) => {
                out.found.push(FoundAddress {
                    host,
                    request: false,
                    line: line_of(*string),
                });
            }
            Address::NotFixed => {
                let line = line_of(*string);
                out.open = Some(out.open.map_or(line, |first| first.min(line)));
            }
            Address::Host(_) | Address::None => {}
        }
        if let Some(port) = local_port(start) {
            let variable = collector.calls.iter().find_map(|(call, _)| {
                let (name, value) = default(collector, names, *call)?;
                (value.id() == string.id()).then(|| fixed_text(name, source))?
            });
            out.locals.push(LocalAddress {
                port,
                address: (*start).to_owned(),
                variable,
                line: line_of(*string),
            });
        }
    }
    // One address for each host and request, at its lowest line.
    out.found
        .sort_by(|a, b| (&a.host, a.request, a.line).cmp(&(&b.host, b.request, b.line)));
    out.found
        .dedup_by(|later, first| later.host == first.host && later.request == first.request);
    out.named.sort();
    out.named.dedup_by(|later, first| later.0 == first.0);
    file.addresses = out;
}

#[cfg(test)]
mod tests;
