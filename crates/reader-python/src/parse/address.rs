use std::collections::HashSet;

use super::collect::{Collector, Piece, pieces};
use super::names::Names;
use super::{PyFile, arguments, fixed_text, line_of};
use ikarita_model::{Address, address_of, local_port};
use serde::{Deserialize, Serialize};

mod head;

use head::{Finder, Trail};
pub(super) use head::{NAMES, STEPS, default};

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

/// True for a sample: `https://hooks.acme.dev/your-key` (D659).
fn is_sample(address: &str) -> bool {
    address.contains("/your-") || address.contains("/your_")
}

/// The addresses of what the walk kept.
pub(super) fn addresses(collector: &Collector<'_, '_>, names: &Names, file: &mut PyFile) {
    let source = collector.source;
    let mut out = Addresses::default();
    let mut known: HashSet<usize> = HashSet::new();
    let options = OPTIONS.iter().any(|name| source.contains(name));
    for (call, scope) in &collector.calls {
        let requests = REQUEST.contains(&collector.called(*call));
        if !requests && !options {
            continue;
        }
        let given = arguments(*call, source);
        let mut values = Vec::new();
        if requests {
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
