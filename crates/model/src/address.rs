//! The addresses of the code (22a, D301, D302): what an address is, its
//! host, the hosts that are never a service, and the facts of the readers
//! that the core joins (the address join, the path join). They are facts
//! of the boundary, not keys of the map data.

use crate::map::Place;
use crate::stable_name::StableName;

/// A string of the code with an address (22a, "AddressFact"). The core
/// decides with the catalog and the own hosts (D305).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AddressFact {
    /// The deepest code part that holds the string.
    pub from: StableName,
    /// The host in lowercase; empty for a read of a variable.
    pub host: String,
    /// True when the address reaches a request call of the same file.
    pub request: bool,
    /// The name of an environment variable that a request call reads
    /// (22a, the Wrangler variables), else `None`.
    pub variable: Option<String>,
    pub place: Place,
}

/// A request call of a website with a path of its own site (22c,
/// "PathCallFact"): `fetch("/api/items")`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PathCallFact {
    pub from: StableName,
    /// The literal start of the path, up to the first `?`, `#` or
    /// substitution.
    pub path: String,
    /// True when a substitution comes before a `?` or a `#`.
    pub open: bool,
    /// The method of the call in capitals: a literal `method:`, the name
    /// of the call (`axios.post`), or `GET` with no method; `None` when
    /// it is not a literal (22c, D482).
    pub method: Option<String>,
    pub place: Place,
}

/// A string of the code with a local address, `http://127.0.0.1:<port>` or
/// `http://localhost:<port>` (27c, "Local addresses", D441): the core
/// draws a line to the one program of the repository that listens on the
/// port.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalCallFact {
    /// The deepest code part that holds the string.
    pub from: StableName,
    pub port: u16,
    /// The address as the code writes it.
    pub address: String,
    /// The environment variable that the code reads with the address as
    /// its default, else `None`.
    pub variable: Option<String>,
    pub place: Place,
}

/// A program that listens on a port: a start script of its manifest has
/// `--port N`, `-p N` or `PORT=N` (27c, D441).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ListenFact {
    pub app: StableName,
    pub port: u16,
}

/// A host of a route of a Wrangler file (22a, "The hosts of the Wrangler
/// routes"): an own host of the repository.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RouteFact {
    /// The `main` of the scope, from the root.
    pub main_path: String,
    pub host: String,
    pub place: Place,
}

/// A variable of a Wrangler file whose value is an address (22a, "The
/// addresses of the Wrangler variables"): the host only.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VarAddressFact {
    pub main_path: String,
    pub name: String,
    pub host: String,
    pub place: Place,
}

/// The entry of a string whose host is not a fixed text (22a, D302): each
/// language reader gives it at the first such string of each file.
pub const HOST_NOT_FIXED: &str = "addresses whose host is not a fixed text";

/// What the start of a string gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Address {
    /// No address: no scheme of the list at the first character, no host,
    /// or a host that is never a service by its form (`localhost`, an IP
    /// address, a host with no `.`).
    None,
    /// An address with this host, in lowercase.
    Host(String),
    /// An address whose host is not a fixed text (D302).
    NotFixed,
}

/// The schemes that count (D301): never a connection string.
const SCHEMES: [&str; 4] = ["https://", "http://", "wss://", "ws://"];

/// The address of a string. `start` is its fixed text up to the first
/// substitution; `complete` is true when the string has no substitution.
/// A host that a substitution cuts is fixed only when its text has a `.`
/// and does not end with `.` or `-` (`https://api.acme.dev${path}`).
#[must_use]
pub fn address_of(start: &str, complete: bool) -> Address {
    let Some(rest) = SCHEMES.iter().find_map(|scheme| {
        start
            .get(..scheme.len())
            .filter(|head| head.eq_ignore_ascii_case(scheme))
            .map(|_| &start[scheme.len()..])
    }) else {
        return Address::None;
    };
    let end = rest.find(['/', '?', '#']);
    let authority = &rest[..end.unwrap_or(rest.len())];
    let authority = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let host = if authority.starts_with('[') {
        authority
    } else {
        authority
            .split_once(':')
            .map_or(authority, |(host, _)| host)
    };
    if end.is_none() && !complete {
        let cut = host.is_empty()
            || !host.contains('.')
            || host.ends_with(['.', '-'])
            || authority.ends_with([':', '@']);
        if cut {
            return Address::NotFixed;
        }
    }
    let host = host.to_ascii_lowercase();
    if host.is_empty() || is_local(&host) {
        return Address::None;
    }
    Address::Host(host)
}

/// True for a host that is never a service by its form (D302):
/// `localhost`, an IP address, a host with no `.`.
fn is_local(host: &str) -> bool {
    host == "localhost"
        || host.ends_with(".localhost")
        || host.starts_with('[')
        || !host.contains('.')
        || host.parse::<std::net::Ipv4Addr>().is_ok()
        || !host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

/// The port of a local address, `http://127.0.0.1:<port>` or
/// `http://localhost:<port>` (27c, D441); `None` for another text.
#[must_use]
pub fn local_port(address: &str) -> Option<u16> {
    let rest = address
        .strip_prefix("http://127.0.0.1:")
        .or_else(|| address.strip_prefix("http://localhost:"))?;
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest[..end].parse().ok().filter(|port| *port > 0)
}

/// True for a reserved name (RFC 2606, RFC 6761): a last label `test`,
/// `example`, `invalid`, `local` or `internal`, and `example.com`,
/// `example.net`, `example.org` and each host under them (D302). The core
/// checks the own hosts first.
#[must_use]
pub fn is_reserved(host: &str) -> bool {
    let last = host.rsplit('.').next().unwrap_or_default();
    matches!(last, "test" | "example" | "invalid" | "local" | "internal")
        || ["example.com", "example.net", "example.org"]
            .iter()
            .any(|name| host == *name || host.ends_with(&format!(".{name}")))
}

#[cfg(test)]
mod tests;
