//! The answers of the service and their headers (14e, "The headers"):
//! the headers of each answer, the content policy, the `Cache-Control`
//! of each route, and the JSON errors of the API (14b).

use ikarita_share::api::RETRY_AFTER;
use serde::Serialize;

/// The headers of each answer (14e). `Cross-Origin-Embedder-Policy` goes
/// with `Cross-Origin-Opener-Policy`: each file of a page is of the same
/// origin, so the page is isolated, and WebKit writes no note that it is
/// not.
const EACH: [(&str, &str); 6] = [
    ("Referrer-Policy", "no-referrer"),
    ("X-Content-Type-Options", "nosniff"),
    (
        "Strict-Transport-Security",
        "max-age=63072000; includeSubDomains",
    ),
    ("Cross-Origin-Opener-Policy", "same-origin"),
    ("Cross-Origin-Embedder-Policy", "require-corp"),
    ("Cross-Origin-Resource-Policy", "same-origin"),
];

/// The content policy of the view of a share, of the files of a view and
/// of each answer of the API (14e). Each other answer starts with it.
pub const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types 'none'";

/// The content policy of a page of the site and of a file of the site
/// (D180, 14e): the fonts of the same origin, and no `fetch`.
pub const SITE_POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types 'none'";

/// The content policy of the home page: the policy of the site, and the
/// live map of the same origin in a frame.
pub const HOME_POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'; frame-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types 'none'";

/// The content policy of the live map (`/example`): the policy of the
/// view, with no `fetch`, and a frame only in a page of the same origin.
/// A shared map keeps `frame-ancestors 'none'`: no site can frame it.
pub const EXAMPLE_POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'self'; require-trusted-types-for 'script'; trusted-types 'none'";

/// `Cache-Control` of `/s/<id>`, of each page of an error and of each
/// answer of `/api/`.
pub const NO_STORE: &str = "no-store";
/// `Cache-Control` of a file of a view: it never changes (D84).
pub const IMMUTABLE: &str = "public, max-age=31536000, immutable";
/// `Cache-Control` of `/` and `/site/<file>`.
pub const ONE_HOUR: &str = "public, max-age=3600";

/// The content types of the files of the service.
pub const HTML: &str = "text/html; charset=utf-8";
const JSON: &str = "application/json";
const OCTETS: &str = "application/octet-stream";

/// One answer: the status, the headers, the body.
#[derive(Debug)]
pub struct Answer {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Answer {
    /// An answer with its content type and `Cache-Control`, and the
    /// headers of each answer.
    pub fn new(status: u16, content_type: Option<&str>, cache: &str, body: Vec<u8>) -> Answer {
        let mut headers: Vec<(String, String)> = EACH
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        headers.push(("Content-Security-Policy".to_owned(), POLICY.to_owned()));
        headers.push(("Cache-Control".to_owned(), cache.to_owned()));
        if let Some(content_type) = content_type {
            headers.push(("Content-Type".to_owned(), content_type.to_owned()));
        }
        Answer {
            status,
            headers,
            body,
        }
    }

    /// Gives the answer another content policy.
    #[must_use]
    pub fn with_policy(mut self, policy: &str) -> Answer {
        for (name, value) in &mut self.headers {
            if name == "Content-Security-Policy" {
                policy.clone_into(value);
            }
        }
        self
    }

    /// Adds a header.
    #[must_use]
    pub fn with(mut self, name: &str, value: &str) -> Answer {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }

    /// The value of a header, for the tests.
    #[cfg(test)]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// A JSON answer of the API.
    pub fn json(status: u16, value: &impl Serialize) -> Answer {
        let body = serde_json::to_vec(value).unwrap_or_default();
        Answer::new(status, Some(JSON), NO_STORE, body)
    }

    /// The locked bytes of a share.
    pub fn octets(body: Vec<u8>) -> Answer {
        Answer::new(200, Some(OCTETS), NO_STORE, body)
    }

    /// An answer with no body.
    pub fn empty(status: u16) -> Answer {
        Answer::new(status, None, NO_STORE, Vec::new())
    }
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    error: ErrorItem<'a>,
}

#[derive(Serialize)]
struct ErrorItem<'a> {
    code: &'a str,
    message: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    expires: Option<&'a str>,
}

/// A JSON error of the API (14b): `{ "error": { "code", "message" } }`.
pub fn error(status: u16, code: &str, message: &str) -> Answer {
    let body = ErrorBody {
        error: ErrorItem {
            code,
            message,
            expires: None,
        },
    };
    Answer::json(status, &body)
}

/// The JSON error `410`, `stopped`, with `expires`.
pub fn stopped(expires: &str) -> Answer {
    let message = format!(
        "This shared link stopped on {} UTC.",
        &expires[..expires.len().min(10)]
    );
    let body = ErrorBody {
        error: ErrorItem {
            code: "stopped",
            message: &message,
            expires: Some(expires),
        },
    };
    Answer::json(410, &body)
}

/// `429`, `too-many-requests`, with `Retry-After: 60`.
pub fn too_many() -> Answer {
    error(
        429,
        "too-many-requests",
        "This address sent too many requests. Wait 60 seconds, then try again.",
    )
    .with("Retry-After", &RETRY_AFTER.to_string())
}

/// `500`, `server-error`.
pub fn server_error() -> Answer {
    error(
        500,
        "server-error",
        "The share service had an error. Try again later.",
    )
}

/// `404`, `not-found`, of the API.
pub fn not_found() -> Answer {
    error(404, "not-found", "This shared map does not exist.")
}

/// `400`, `bad-id`.
pub fn bad_id() -> Answer {
    error(
        400,
        "bad-id",
        "The identifier of a share is 22 characters of A-Z, a-z, 0-9, - and _.",
    )
}

/// `405`, `method`, with the methods of the route in `Allow`.
pub fn method(method: &str, allowed: &str) -> Answer {
    error(
        405,
        "method",
        &format!("The method {method} is not allowed on this path."),
    )
    .with("Allow", allowed)
}

/// `301`: the address of a page that moved (`/guide` to `/guide/`).
pub fn moved(to: &str) -> Answer {
    Answer::new(301, None, ONE_HOUR, Vec::new())
        .with_policy(SITE_POLICY)
        .with("Location", to)
}

/// Escapes a text for HTML (14b, the token `{{DATE}}`).
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
