//! The API, the routes, the headers and the views against the local
//! runtime (14b, "Tests", 1 and 3 to 7; 14e, "The headers").

use std::sync::atomic::{AtomicU32, Ordering};

use super::http::{Answer, Request};
use super::service::{OTHER_VERSION, Service, VERSION};

static SENDER: AtomicU32 = AtomicU32::new(1);

/// A new address for each request that the limits count, so that the
/// limit of 5 `POST` a minute of one sender never stops a test.
pub fn new_sender() -> String {
    let n = SENDER.fetch_add(1, Ordering::SeqCst);
    format!("10.{}.{}.{}", (n >> 16) & 255, (n >> 8) & 255, n & 255)
}

pub const TOKEN: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";
/// The SHA-256 of `TOKEN` in hexadecimal.
pub const TOKEN_HASH: &str = "ea866a757e4c38babfa8127cbe9a409d3e1f93a00ff1488ff735fcf917afffd0";

/// Locked bytes of `n` bytes: the magic, then zeros.
pub fn locked(n: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; n];
    bytes[..4].copy_from_slice(b"IKS1");
    bytes
}

/// A valid `POST` of a new share.
pub fn post(version: &str, days: &str) -> Request {
    Request::new("POST", "/api/v1/shares")
        .header("CF-Connecting-IP", &new_sender())
        .header("Ikarita-Version", version)
        .header("Ikarita-Days", days)
        .header("Ikarita-Delete-Hash", TOKEN_HASH)
}

/// Stores a share and gives its answer.
pub fn store(service: &Service, version: &str, days: &str) -> serde_json::Value {
    let answer = post(version, days).body(locked(49)).send(service.port);
    assert_eq!(answer.status, 201, "{}", answer.text());
    answer.json()
}

/// The headers of each answer (14e).
pub fn assert_headers(answer: &Answer, cache: &str) {
    assert_policy(answer, cache, VIEW_POLICY);
}

/// The content policy of the view, of the files of a view and of the API.
const VIEW_POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types 'none'";
/// The content policy of the pages and the files of the site (D180).
const SITE_POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types 'none'";

/// The headers of 14e with the content policy of the route.
fn assert_policy(answer: &Answer, cache: &str, policy: &str) {
    for (name, value) in [
        ("Referrer-Policy", "no-referrer"),
        ("X-Content-Type-Options", "nosniff"),
        (
            "Strict-Transport-Security",
            "max-age=63072000; includeSubDomains",
        ),
        ("Cross-Origin-Opener-Policy", "same-origin"),
        ("Cross-Origin-Embedder-Policy", "require-corp"),
        ("Cross-Origin-Resource-Policy", "same-origin"),
        ("Cache-Control", cache),
        ("Content-Security-Policy", policy),
    ] {
        assert_eq!(answer.all(name), [value], "{name} of {answer:?}");
    }
    assert!(answer.header("Set-Cookie").is_none());
    assert!(answer.header("Access-Control-Allow-Origin").is_none());
}

#[test]
fn each_route_and_each_error_of_the_api() {
    let service = Service::start();
    let port = service.port;
    let answer = post(VERSION, "30").body(locked(49)).send(port);
    assert_eq!(answer.status, 201, "{}", answer.text());
    assert_headers(&answer, "no-store");
    assert_eq!(answer.header("Content-Type"), Some("application/json"));
    let created = answer.json();
    let id = created["id"].as_str().expect("an id").to_owned();
    assert_eq!(id.len(), 22);
    assert_eq!(created["url"], format!("{}/s/{id}", service.origin()));
    assert_eq!(
        answer.text(),
        format!(
            r#"{{"id":"{id}","url":"{}/s/{id}","created":{},"expires":{},"bytes":49}}"#,
            service.origin(),
            created["created"],
            created["expires"]
        )
    );

    let got = Request::new("GET", &format!("/api/v1/shares/{id}")).send(port);
    assert_eq!(got.status, 200);
    assert_eq!(got.body, locked(49));
    assert_eq!(got.header("Content-Type"), Some("application/octet-stream"));
    assert_eq!(got.header("Ikarita-Created"), created["created"].as_str());
    assert_eq!(got.header("Ikarita-Expires"), created["expires"].as_str());
    assert_eq!(got.header("Ikarita-Version"), Some(VERSION));
    assert_headers(&got, "no-store");
    let head = Request::new("HEAD", &format!("/api/v1/shares/{id}")).send(port);
    assert_eq!((head.status, head.body.len()), (200, 0));

    let with = |name: &str, value: Option<&str>| {
        let mut request = post(VERSION, "30");
        request.headers.retain(|(key, _)| key != name);
        match value {
            Some(value) => request.header(name, value),
            None => request,
        }
    };
    let cases: Vec<(Request, u16, &str)> = vec![
        (
            with("Ikarita-Version", None).body(locked(49)),
            400,
            "bad-version",
        ),
        (
            with("Ikarita-Version", Some("9.9.9")).body(locked(49)),
            422,
            "version-unknown",
        ),
        (
            with("Ikarita-Days", Some("91")).body(locked(49)),
            400,
            "bad-days",
        ),
        (
            with("Ikarita-Delete-Hash", Some("x")).body(locked(49)),
            400,
            "bad-delete-hash",
        ),
        (
            with("Transfer-Encoding", Some("chunked")),
            411,
            "length-required",
        ),
        (
            post(VERSION, "30").body(locked(2_097_153)),
            413,
            "too-large",
        ),
        (post(VERSION, "30").body(locked(31)), 400, "not-locked-data"),
        (
            post(VERSION, "30").body(b"IKS2".repeat(10)),
            400,
            "not-locked-data",
        ),
    ];
    for (request, status, code) in cases {
        let mut request = request;
        if request
            .headers
            .iter()
            .any(|(name, _)| name == "Transfer-Encoding")
        {
            // A chunked body of 49 bytes: no Content-Length.
            let mut body = b"31\r\n".to_vec();
            body.extend(locked(49));
            body.extend(b"\r\n0\r\n\r\n");
            request.body = body;
        }
        let answer = request.send(port);
        assert_eq!(
            (answer.status, answer.code()),
            (status, code.to_owned()),
            "{}",
            answer.text()
        );
        assert_headers(&answer, "no-store");
    }
    // A body shorter than its Content-Length never reaches the Worker in
    // the local runtime: its proxy (miniflare) answers 500 itself. The
    // unit test of the Worker code checks that case (`not-locked-data`).

    let unknown = with("Ikarita-Version", Some("9.9.9"))
        .body(locked(49))
        .send(port);
    assert_eq!(
        unknown.json()["error"]["message"],
        "This service has no view for ikarita 9.9.9."
    );
    let large = post(VERSION, "30").body(locked(2_097_153)).send(port);
    assert_eq!(
        large.text(),
        r#"{"error":{"code":"too-large","message":"The locked map is larger than 2097152 bytes (2 MiB)."}}"#
    );

    for (request, status, code) in [
        (Request::new("GET", "/api/v1/shares/short"), 400, "bad-id"),
        (
            Request::new("GET", "/api/v1/shares/AAAAAAAAAAAAAAAAAAAAAA"),
            404,
            "not-found",
        ),
        (Request::new("GET", "/api/v1/other"), 404, "api-unknown"),
        (Request::new("GET", "/api/v1/shares"), 405, "method"),
        (
            Request::new("PUT", &format!("/api/v1/shares/{id}")),
            405,
            "method",
        ),
        (Request::new("POST", "/"), 405, "method"),
    ] {
        let answer = request.send(port);
        assert_eq!((answer.status, answer.code()), (status, code.to_owned()));
        assert_headers(&answer, "no-store");
    }

    let delete = |token: &str| {
        Request::new("DELETE", &format!("/api/v1/shares/{id}"))
            .header("CF-Connecting-IP", &new_sender())
            .header("Ikarita-Delete-Token", token)
            .send(port)
    };
    let bad = delete("short");
    assert_eq!(
        (bad.status, bad.code()),
        (400, "bad-delete-token".to_owned())
    );
    let wrong = delete("BAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8");
    assert_eq!(
        (wrong.status, wrong.code()),
        (403, "wrong-delete-token".to_owned())
    );
    let deleted = delete(TOKEN);
    assert_eq!((deleted.status, deleted.body.len()), (204, 0));
    assert_headers(&deleted, "no-store");
    let again = delete(TOKEN);
    assert_eq!((again.status, again.code()), (404, "not-found".to_owned()));
}

#[test]
fn two_shares_of_the_same_bytes_get_two_identifiers() {
    let service = Service::start();
    let a = store(&service, VERSION, "30");
    let b = store(&service, VERSION, "30");
    assert_ne!(a["id"], b["id"]);
    for share in [a, b] {
        let got = Request::new(
            "GET",
            &format!("/api/v1/shares/{}", share["id"].as_str().unwrap_or("")),
        )
        .send(service.port);
        assert_eq!(got.status, 200);
    }
}

#[test]
fn at_least_one_of_20_quick_posts_from_one_address_is_refused() {
    let service = Service::start();
    let mut refused = None;
    for _ in 0..20 {
        let answer = Request::new("POST", "/api/v1/shares")
            .header("CF-Connecting-IP", "192.0.2.77")
            .header("Ikarita-Version", VERSION)
            .header("Ikarita-Days", "30")
            .header("Ikarita-Delete-Hash", TOKEN_HASH)
            .body(locked(49))
            .send(service.port);
        if answer.status == 429 {
            refused = Some(answer);
        }
    }
    let refused = refused.expect("one 429");
    assert_eq!(refused.code(), "too-many-requests");
    assert_eq!(refused.header("Retry-After"), Some("60"));
}

#[test]
fn a_share_of_each_view_opens_and_each_route_has_its_headers() {
    let service = Service::start();
    let port = service.port;
    for version in [VERSION, OTHER_VERSION] {
        let id = store(&service, version, "30")["id"]
            .as_str()
            .expect("an id")
            .to_owned();
        let page = Request::new("GET", &format!("/s/{id}")).send(port);
        assert_eq!(page.status, 200);
        let view = std::fs::read(Service::assets().join("v").join(version).join("view.html"))
            .expect("the view");
        assert_eq!(page.body, view);
        assert_eq!(
            page.header("Content-Type"),
            Some("text/html; charset=utf-8")
        );
        assert_headers(&page, "no-store");
        // The file itself, with no redirect (`html_handling = "none"`).
        let file = Request::new("GET", &format!("/v/{version}/view.html")).send(port);
        assert_eq!((file.status, &file.body), (200, &view));
        assert_headers(&file, "public, max-age=31536000, immutable");
        for name in ["ground.js", "view.css", "view.js"] {
            let answer = Request::new("GET", &format!("/v/{version}/{name}")).send(port);
            assert_eq!(answer.status, 200, "{name}");
            assert_headers(&answer, "public, max-age=31536000, immutable");
        }
    }
    let home = Request::new("GET", "/").send(port);
    assert_eq!(home.status, 200);
    let framing = SITE_POLICY.replace("font-src 'self';", "font-src 'self'; frame-src 'self';");
    assert_policy(&home, "public, max-age=3600", &framing);
    let example = Request::new("GET", "/example").send(port);
    assert_eq!(example.status, 200);
    let framed = SITE_POLICY
        .replace(" font-src 'self';", "")
        .replace("frame-ancestors 'none'", "frame-ancestors 'self'");
    assert_policy(&example, "public, max-age=3600", &framed);
    for path in [
        "/privacy",
        "/guide/",
        "/guide/commands",
        "/site/site.css",
        "/site/site.js",
        "/site/fonts/dm-sans.woff2",
        "/robots.txt",
    ] {
        let answer = Request::new("GET", path).send(port);
        assert_eq!(answer.status, 200, "{path}");
        assert_policy(&answer, "public, max-age=3600", SITE_POLICY);
    }
    for path in [
        "/s/AAAAAAAAAAAAAAAAAAAAAA",
        "/s/short",
        "/nothing",
        "/v/9.9.9/view.html",
        "/site/home.html",
        "/guide/none",
    ] {
        let answer = Request::new("GET", path).send(port);
        assert_eq!(answer.status, 404, "{path}");
        let page = std::fs::read(Service::assets().join("site/not-found.html")).expect("the page");
        assert_eq!(answer.body, page, "{path}");
        assert_policy(&answer, "no-store", SITE_POLICY);
    }
}

#[test]
fn the_privacy_page_has_the_report_line_only_with_an_address() {
    let line = "To report a shared map, write to";
    let service = Service::start();
    let home = Request::new("GET", "/privacy").send(service.port);
    assert!(
        home.text()
            .contains("<a href=\"mailto:report@share.example\">report@share.example</a>")
    );
    assert!(!home.text().contains("{{REPORT}}"));
    drop(service);
    let state = super::service::new_state();
    let empty = Service::with(&state, 0, Some(""));
    let home = Request::new("GET", "/privacy").send(empty.port);
    assert_eq!(home.status, 200);
    assert!(!home.text().contains(line));
    assert!(!home.text().contains("{{REPORT}}"));
}
