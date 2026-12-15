//! The address of a share service (14a, "The address of the service"):
//! the default, the option and the variable, the check and the normalised
//! form; and the argument of `unshare`: a shared link or an identifier
//! (14c, "ikarita unshare").

use std::ffi::OsString;
use std::net::Ipv6Addr;

use ikarita_model::NAME;
use ikarita_share::api::{PAGE_PREFIX, is_id};

/// The default address of the share service, `https://<name>.dev`: the
/// one place that defines it (D62, D88).
#[must_use]
pub fn default_service() -> String {
    format!("https://{NAME}.dev")
}

/// The name of the variable of the address (D87, D148).
#[must_use]
pub fn service_variable() -> String {
    format!("{}_SHARE_SERVICE", NAME.to_ascii_uppercase())
}

/// The address that `share` uses, as given: the option, else the
/// variable when it is set and not empty, else the default.
#[must_use]
pub fn given_service(option: Option<&str>, env: &[(OsString, OsString)]) -> String {
    if let Some(option) = option {
        return option.to_owned();
    }
    let name = service_variable();
    env.iter()
        .rev()
        .find(|(key, _)| key.as_os_str() == name.as_str())
        .map(|(_, value)| value.to_string_lossy().into_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(default_service)
}

/// A valid address of a share service, in its normalised form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    /// `https` or `http`.
    pub scheme: &'static str,
    /// The host in lowercase; an IPv6 address in `[` `]`.
    pub host: String,
    /// The port; none for the default port of the scheme.
    pub port: Option<u16>,
}

impl Address {
    /// Checks and normalises an address (14a): `https://<host>[:<port>]`
    /// with one optional `/` at the end; `http://` only for `localhost`,
    /// `127.0.0.1` and `[::1]`; no user, password, path, query or
    /// fragment. The host is written in lowercase, and the default port is
    /// removed.
    #[must_use]
    pub fn parse(text: &str) -> Option<Address> {
        let (scheme, rest) = match text.strip_prefix("https://") {
            Some(rest) => ("https", rest),
            None => ("http", text.strip_prefix("http://")?),
        };
        let authority = rest.strip_suffix('/').unwrap_or(rest);
        if authority.is_empty() || authority.contains(['@', '/', '?', '#', '\\']) {
            return None;
        }
        let (host, port) = host_and_port(authority)?;
        let local = ["localhost", "127.0.0.1", "[::1]"].contains(&host.as_str());
        if scheme == "http" && !local {
            return None;
        }
        let default = if scheme == "https" { 443 } else { 80 };
        Some(Address {
            scheme,
            host,
            port: port.filter(|port| *port != default),
        })
    }

    /// The normalised text: `<scheme>://<host>[:<port>]`.
    #[must_use]
    pub fn text(&self) -> String {
        match self.port {
            Some(port) => format!("{}://{}:{port}", self.scheme, self.host),
            None => format!("{}://{}", self.scheme, self.host),
        }
    }
}

/// The host in lowercase and the port of an authority with no user.
fn host_and_port(authority: &str) -> Option<(String, Option<u16>)> {
    let (host, port) = if let Some(inside) = authority.strip_prefix('[') {
        let (address, after) = inside.split_once(']')?;
        address.parse::<Ipv6Addr>().ok()?;
        let port = match after {
            "" => None,
            _ => Some(after.strip_prefix(':')?),
        };
        (format!("[{}]", address.to_ascii_lowercase()), port)
    } else {
        let (host, port) = match authority.rsplit_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        };
        if !is_host_name(host) {
            return None;
        }
        (host.to_ascii_lowercase(), port)
    };
    let port = match port {
        None => None,
        Some(digits) => Some(port_number(digits)?),
    };
    Some((host, port))
}

/// A name of a host or an IPv4 address: labels of ASCII letters, digits
/// and `-`, joined with `.`; no empty label, no label that starts or ends
/// with `-`.
fn is_host_name(host: &str) -> bool {
    !host.is_empty()
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
}

/// A port: 1 to 5 digits, from 1 to 65535.
fn port_number(digits: &str) -> Option<u16> {
    if digits.is_empty() || digits.len() > 5 || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u16>().ok().filter(|port| *port > 0)
}

/// The argument of `unshare` (14c, step 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// A link: its service and its identifier.
    Link { service: Address, id: String },
    /// An identifier alone.
    Id(String),
}

impl Target {
    /// Reads the argument: a link whose path is `/s/<identifier>` (the part
    /// after `#` is ignored), or an identifier.
    #[must_use]
    pub fn parse(text: &str) -> Option<Target> {
        if text.starts_with("https://") || text.starts_with("http://") {
            let before = text.split_once('#').map_or(text, |(before, _)| before);
            let (scheme, rest) = before.split_once("://")?;
            let at = rest.find('/')?;
            let (authority, path) = rest.split_at(at);
            let id = path.strip_prefix(PAGE_PREFIX)?;
            if !is_id(id) {
                return None;
            }
            let service = Address::parse(&format!("{scheme}://{authority}"))?;
            return Some(Target::Link {
                service,
                id: id.to_owned(),
            });
        }
        is_id(text).then(|| Target::Id(text.to_owned()))
    }

    /// The identifier of the share.
    #[must_use]
    pub fn id(&self) -> &str {
        match self {
            Target::Link { id, .. } | Target::Id(id) => id,
        }
    }
}

#[cfg(test)]
mod tests;
