//! The requests of `share` and `unshare` to the share service (14c, "The
//! request"): `ureq` with rustls, its `ring` provider and the root
//! certificates of the system (16d). Each request has only the headers
//! that 14c names, follows no redirect, has 10 seconds to connect and 60
//! seconds in all, and obeys the proxy variables of the environment.

use std::ffi::OsString;
use std::io;
use std::sync::Arc;
use std::time::Duration;

use ikarita_model::NAME;
use ikarita_share::api::{SHARES_ROUTE, header};
use ureq::tls::{Certificate, RootCerts, TlsConfig, TlsProvider};
use ureq::{Agent, Proxy};

use super::address::Address;
use crate::messages::without_number;

/// The time limit to connect (14c).
const CONNECT: Duration = Duration::from_secs(10);
/// The time limit of the whole request (14c).
const WHOLE: Duration = Duration::from_secs(60);
/// The most bytes of an answer that the tool reads: an answer of the API
/// is a small JSON document.
const MAX_ANSWER: u64 = 1 << 20;

/// Why a request got no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// No connection: the reason (`share-network`).
    Network(String),
    /// The time limit ended (`share-timeout`).
    Timeout,
}

/// An answer of the service.
#[derive(Clone, Debug)]
pub struct Answer {
    pub status: u16,
    /// The value of `Retry-After`.
    pub retry_after: Option<String>,
    pub body: Vec<u8>,
}

impl Answer {
    /// The body as JSON, when it is JSON.
    #[must_use]
    pub fn json(&self) -> Option<serde_json::Value> {
        serde_json::from_slice(&self.body).ok()
    }

    /// The code and the message of a JSON error of the API (14b), when
    /// the body is one.
    #[must_use]
    pub fn api_error(&self) -> Option<(String, String)> {
        let json = self.json()?;
        let error = json.get("error")?;
        let code = error.get("code")?.as_str()?.to_owned();
        let message = error.get("message")?.as_str()?.to_owned();
        Some((code, message))
    }
}

/// The values of one call: the service, the version of the tool and the
/// environment (for the proxy).
pub struct Client<'a> {
    pub service: &'a Address,
    pub version: &'a str,
    pub env: &'a [(OsString, OsString)],
}

impl Client<'_> {
    /// `POST <service>/api/v1/shares` with the locked bytes (14c).
    ///
    /// # Errors
    ///
    /// `Failure` when there is no answer.
    pub fn post(&self, days: u32, delete_hash: &str, locked: &[u8]) -> Result<Answer, Failure> {
        let url = format!("{}{SHARES_ROUTE}", self.service.text());
        let request = self
            .agent()?
            .post(&url)
            .header("Content-Type", "application/octet-stream")
            .header(header("Version"), self.version)
            .header(header("Days"), days.to_string())
            .header(header("Delete-Hash"), delete_hash);
        answer(request.send(locked))
    }

    /// `DELETE <service>/api/v1/shares/<id>` with the delete token (14c).
    ///
    /// # Errors
    ///
    /// `Failure` when there is no answer.
    pub fn delete(&self, id: &str, token: &str) -> Result<Answer, Failure> {
        let url = format!("{}{SHARES_ROUTE}/{id}", self.service.text());
        let request = self
            .agent()?
            .delete(&url)
            .header(header("Delete-Token"), token);
        answer(request.call())
    }

    /// The agent of one request: no redirect, no `Accept`, the
    /// `User-Agent` of the tool, the time limits, the proxy and TLS.
    fn agent(&self) -> Result<Agent, Failure> {
        let mut config = Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .accept("")
            .accept_encoding("")
            .user_agent(format!("{NAME}/{}", self.version))
            .timeout_connect(Some(CONNECT))
            .timeout_global(Some(WHOLE))
            .proxy(proxy(self.env, &self.service.host)?);
        if self.service.scheme == "https" {
            config = config.tls_config(tls());
        }
        Ok(config.build().into())
    }
}

/// The TLS of the tool: rustls with its `ring` provider and the root
/// certificates of the system, so that a company that has its own
/// certificate authority works (14c). rustls 0.23.48 marks the `ring`
/// provider as deprecated, because it has no post-quantum key exchange;
/// 14c keeps it (16d).
#[allow(deprecated)]
fn tls() -> TlsConfig {
    let found = rustls_native_certs::load_native_certs();
    let roots: Vec<Certificate<'static>> = found
        .certs
        .iter()
        .map(|cert| Certificate::from_der(cert.as_ref()).to_owned())
        .collect();
    TlsConfig::builder()
        .provider(TlsProvider::Rustls)
        .root_certs(RootCerts::Specific(Arc::new(roots)))
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .build()
}

/// The value of the first variable that is set and not empty.
fn variable(env: &[(OsString, OsString)], names: &[&str]) -> Option<(String, String)> {
    names.iter().find_map(|name| {
        env.iter()
            .rev()
            .find(|(key, _)| key.as_os_str() == *name)
            .map(|(_, value)| value.to_string_lossy().into_owned())
            .filter(|value| !value.is_empty())
            .map(|value| ((*name).to_owned(), value))
    })
}

/// The proxy of the environment (14c): `HTTPS_PROXY`, else `ALL_PROXY`
/// (each also in lowercase), unless `NO_PROXY` names the host.
fn proxy(env: &[(OsString, OsString)], host: &str) -> Result<Option<Proxy>, Failure> {
    let Some((name, value)) = variable(
        env,
        &["HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy"],
    ) else {
        return Ok(None);
    };
    let skip =
        variable(env, &["NO_PROXY", "no_proxy"]).is_some_and(|(_, list)| no_proxy(&list, host));
    if skip {
        return Ok(None);
    }
    Proxy::new(&value)
        .map(Some)
        .map_err(|_| Failure::Network(format!("the proxy address in {name} is not valid")))
}

/// True when the list of `NO_PROXY` names the host: `*`, the host, or a
/// domain of the host (`example.com` or `.example.com` for
/// `share.example.com`). An entry with a port counts for each port.
#[must_use]
pub fn no_proxy(list: &str, host: &str) -> bool {
    let host = host.trim_start_matches('[').trim_end_matches(']');
    list.split(',').map(str::trim).any(|entry| {
        let entry = entry.to_ascii_lowercase();
        let entry = match entry.rsplit_once(':') {
            Some((name, port))
                if !name.contains(':') && port.bytes().all(|c| c.is_ascii_digit()) =>
            {
                name.to_owned()
            }
            _ => entry.clone(),
        };
        let entry = entry.trim_start_matches('[').trim_end_matches(']');
        let entry = entry.strip_prefix('.').unwrap_or(entry);
        !entry.is_empty() && (entry == "*" || host == entry || host.ends_with(&format!(".{entry}")))
    })
}

/// The answer, or why there is none.
fn answer(
    result: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
) -> Result<Answer, Failure> {
    let mut response = result.map_err(|error| failure(&error))?;
    let status = response.status().as_u16();
    let retry_after = response
        .headers()
        .get("Retry-After")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let body = response
        .body_mut()
        .with_config()
        .limit(MAX_ANSWER)
        .read_to_vec()
        .map_err(|error| failure(&error))?;
    Ok(Answer {
        status,
        retry_after,
        body,
    })
}

/// The failure of an error of the client.
fn failure(error: &ureq::Error) -> Failure {
    match error {
        ureq::Error::Timeout(_) => Failure::Timeout,
        ureq::Error::Io(io) if io.kind() == io::ErrorKind::TimedOut => Failure::Timeout,
        ureq::Error::Io(io) => Failure::Network(without_number(&io.to_string())),
        ureq::Error::HostNotFound => {
            Failure::Network("the name of the host was not found".to_owned())
        }
        other => Failure::Network(without_number(&other.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::no_proxy;

    #[test]
    fn the_hosts_of_no_proxy() {
        assert!(no_proxy("*", "share.example"));
        assert!(no_proxy("example.com", "share.example.com"));
        assert!(no_proxy(" .example.com ", "share.example.com"));
        assert!(no_proxy("a.test,example.com:443", "example.com"));
        assert!(no_proxy("localhost,127.0.0.1", "127.0.0.1"));
        assert!(no_proxy("::1", "[::1]"));
        assert!(!no_proxy("example.com", "badexample.com"));
        assert!(!no_proxy("", "example.com"));
        assert!(!no_proxy("other.test", "example.com"));
    }
}
