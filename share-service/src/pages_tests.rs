//! The unit tests of the pages, the headers, the log and the scheduled
//! handler (14b "Tests" 2, 6 and 7; 14e "The headers"; 14f "Tests").

use crate::answer::{EXAMPLE_POLICY, HOME_POLICY, POLICY, SITE_POLICY};
use crate::api_tests::{NOW, VERSION, code, send, settings, stored};
use crate::fake::{Fake, Sent, run};
use crate::platform::{Settings, service_now};
use crate::route::answer;
use crate::sweep::sweep;

/// A stand-in with a view and the pages of the site.
fn site() -> Fake {
    let fake = Fake::new().with_view(VERSION);
    for (name, text) in [
        ("home.html", "home page"),
        ("privacy.html", "<p>privacy</p>{{REPORT}}<p>end</p>"),
        ("guide/start.html", "start page"),
        ("guide/commands.html", "commands page"),
        ("example.html", "example page"),
        ("fonts/dm-sans.woff2", "font"),
        ("robots.txt", "robots"),
        ("not-found.html", "not-found page"),
        ("stopped.html", "stopped on {{DATE}} UTC"),
        ("service-error.html", "service-error page"),
        ("site.css", "css"),
        ("site.js", "js"),
    ] {
        fake.assets
            .borrow_mut()
            .insert(format!("/site/{name}"), text.as_bytes().to_vec());
    }
    fake
}

fn body(answer: &crate::answer::Answer) -> String {
    String::from_utf8_lossy(&answer.body).into_owned()
}

#[test]
fn each_answer_has_the_headers_of_14e_and_no_cookie() {
    let fake = site();
    let id = stored(&fake, "30");
    let routes: Vec<(&str, String, &str, &str)> = vec![
        ("GET", format!("/s/{id}"), "no-store", POLICY),
        ("GET", format!("/api/v1/shares/{id}"), "no-store", POLICY),
        (
            "GET",
            format!("/v/{VERSION}/view.js"),
            "public, max-age=31536000, immutable",
            POLICY,
        ),
        ("GET", "/".to_owned(), "public, max-age=3600", HOME_POLICY),
        (
            "GET",
            "/privacy".to_owned(),
            "public, max-age=3600",
            SITE_POLICY,
        ),
        (
            "GET",
            "/guide/".to_owned(),
            "public, max-age=3600",
            SITE_POLICY,
        ),
        (
            "GET",
            "/example".to_owned(),
            "public, max-age=3600",
            EXAMPLE_POLICY,
        ),
        (
            "GET",
            "/site/site.css".to_owned(),
            "public, max-age=3600",
            SITE_POLICY,
        ),
        (
            "GET",
            "/robots.txt".to_owned(),
            "public, max-age=3600",
            SITE_POLICY,
        ),
        (
            "GET",
            "/guide".to_owned(),
            "public, max-age=3600",
            SITE_POLICY,
        ),
        ("GET", "/nothing".to_owned(), "no-store", SITE_POLICY),
        ("GET", "/api/v2/shares".to_owned(), "no-store", POLICY),
        ("PUT", "/api/v1/shares".to_owned(), "no-store", POLICY),
    ];
    for (method, path, cache, policy) in routes {
        let answer = send(&fake, Sent::new(method, &path), NOW);
        assert_eq!(
            answer.header("Referrer-Policy"),
            Some("no-referrer"),
            "{path}"
        );
        assert_eq!(answer.header("X-Content-Type-Options"), Some("nosniff"));
        assert_eq!(
            answer.header("Strict-Transport-Security"),
            Some("max-age=63072000; includeSubDomains")
        );
        assert_eq!(
            answer.header("Cross-Origin-Opener-Policy"),
            Some("same-origin")
        );
        assert_eq!(
            answer.header("Cross-Origin-Resource-Policy"),
            Some("same-origin")
        );
        assert_eq!(
            answer.header("Content-Security-Policy"),
            Some(policy),
            "{path}"
        );
        assert_eq!(answer.header("Cache-Control"), Some(cache), "{path}");
        assert_eq!(answer.header("Set-Cookie"), None);
        assert_eq!(answer.header("Access-Control-Allow-Origin"), None);
    }
}

#[test]
fn the_routes_give_their_files_and_pages() {
    let fake = site();
    let id = stored(&fake, "30");
    let view = send(&fake, Sent::new("GET", &format!("/s/{id}")), NOW);
    assert_eq!(
        (view.status, body(&view)),
        (200, format!("{VERSION} view.html"))
    );
    assert_eq!(
        view.header("Content-Type"),
        Some("text/html; charset=utf-8")
    );
    let script = send(
        &fake,
        Sent::new("GET", &format!("/v/{VERSION}/view.js")),
        NOW,
    );
    assert_eq!(
        script.header("Content-Type"),
        Some("text/javascript; charset=utf-8")
    );
    let style = send(
        &fake,
        Sent::new("HEAD", &format!("/v/{VERSION}/view.css")),
        NOW,
    );
    assert_eq!(
        style.header("Content-Type"),
        Some("text/css; charset=utf-8")
    );
    for path in [
        "/v/9.9.9/view.html",
        "/v/../view.html",
        "/v/0.1.0/other.js",
        "/site/home.html",
        "/x",
    ] {
        let answer = send(&fake, Sent::new("GET", path), NOW);
        assert_eq!(
            (answer.status, body(&answer)),
            (404, "not-found page".to_owned()),
            "{path}"
        );
    }
    let missing = send(&fake, Sent::new("GET", "/s/AAAAAAAAAAAAAAAAAAAAAB"), NOW);
    assert_eq!(
        (missing.status, body(&missing)),
        (404, "not-found page".to_owned())
    );
    let bad = send(&fake, Sent::new("GET", "/s/short"), NOW);
    assert_eq!((bad.status, body(&bad)), (404, "not-found page".to_owned()));
    let unknown = send(&fake, Sent::new("GET", "/api/v1/other"), NOW);
    assert_eq!(
        (unknown.status, code(&unknown)),
        (404, "api-unknown".to_owned())
    );
    for (method, path, allow) in [
        ("GET", "/api/v1/shares", "POST"),
        (
            "POST",
            "/api/v1/shares/AAAAAAAAAAAAAAAAAAAAAA",
            "GET, HEAD, DELETE",
        ),
        ("POST", "/", "GET, HEAD"),
        ("DELETE", "/s/AAAAAAAAAAAAAAAAAAAAAA", "GET, HEAD"),
    ] {
        let answer = send(&fake, Sent::new(method, path), NOW);
        assert_eq!(
            (answer.status, code(&answer)),
            (405, "method".to_owned()),
            "{method} {path}"
        );
        assert_eq!(answer.header("Allow"), Some(allow));
    }
}

#[test]
fn an_expired_share_shows_the_page_stopped_with_its_date() {
    let fake = site();
    let id = stored(&fake, "1");
    let page = send(&fake, Sent::new("GET", &format!("/s/{id}")), NOW + 86_400);
    assert_eq!(
        (page.status, body(&page)),
        (410, "stopped on 2026-12-14 UTC".to_owned())
    );
    assert_eq!(page.header("Cache-Control"), Some("no-store"));
    assert!(fake.objects.borrow().is_empty());
}

#[test]
fn a_share_of_a_version_with_no_view_is_the_page_service_error() {
    let fake = site();
    let id = stored(&fake, "30");
    fake.assets
        .borrow_mut()
        .retain(|path, _| !path.starts_with("/v/"));
    let page = send(&fake, Sent::new("GET", &format!("/s/{id}")), NOW);
    assert_eq!(
        (page.status, body(&page)),
        (500, "service-error page".to_owned())
    );
}

#[test]
fn the_privacy_page_has_the_report_line_of_the_address() {
    let fake = site();
    let page = run(answer(
        &fake,
        &mut Sent::new("GET", "/privacy"),
        &settings(NOW),
    ));
    assert_eq!(
        body(&page),
        "<p>privacy</p><p class=\"report\">To report a shared map, write to <a href=\"mailto:report@share.example\">report@share.example</a> with its complete link.</p><p>end</p>"
    );
    let empty = Settings {
        now: Some(NOW),
        report_address: String::new(),
    };
    let page = run(answer(&fake, &mut Sent::new("GET", "/privacy"), &empty));
    assert_eq!(
        body(&page),
        "<p>privacy</p><p>The operator of this share service gave no address to report a shared map.</p><p>end</p>"
    );
}

#[test]
fn the_pages_and_the_files_of_the_site_have_their_routes() {
    let fake = site();
    for (path, text, kind) in [
        ("/", "home page", "text/html; charset=utf-8"),
        ("/guide/", "start page", "text/html; charset=utf-8"),
        (
            "/guide/commands",
            "commands page",
            "text/html; charset=utf-8",
        ),
        ("/example", "example page", "text/html; charset=utf-8"),
        ("/site/fonts/dm-sans.woff2", "font", "font/woff2"),
        ("/robots.txt", "robots", "text/plain; charset=utf-8"),
    ] {
        let answer = send(&fake, Sent::new("GET", path), NOW);
        assert_eq!(
            (answer.status, body(&answer)),
            (200, text.to_owned()),
            "{path}"
        );
        assert_eq!(answer.header("Content-Type"), Some(kind), "{path}");
    }
    let moved = send(&fake, Sent::new("GET", "/guide"), NOW);
    assert_eq!(moved.status, 301);
    assert_eq!(moved.header("Location"), Some("/guide/"));
    for path in [
        "/guide/read-the-map",
        "/guide/start",
        "/site/guide/start.html",
        "/site/example.html",
        "/site/fonts/../site.css",
        "/site/fonts/none.woff2",
        "/robots",
    ] {
        let answer = send(&fake, Sent::new("GET", path), NOW);
        assert_eq!(
            (answer.status, body(&answer)),
            (404, "not-found page".to_owned()),
            "{path}"
        );
    }
    let post = send(&fake, Sent::new("POST", "/privacy"), NOW);
    assert_eq!(post.status, 405);
}

#[test]
fn the_time_of_the_service_adds_the_offset() {
    assert_eq!(service_now(100, None), Some(100));
    assert_eq!(service_now(100, Some("86400")), Some(86_500));
    assert_eq!(service_now(100, Some("-50")), Some(50));
    for bad in ["", "1.5", "x", "+5", "-", " 5"] {
        assert_eq!(service_now(100, Some(bad)), None, "{bad}");
    }
    let fake = site();
    let broken = Settings {
        now: None,
        report_address: String::new(),
    };
    let answer = run(answer(&fake, &mut Sent::new("GET", "/"), &broken));
    assert_eq!(
        (answer.status, code(&answer)),
        (500, "server-error".to_owned())
    );
}

#[test]
fn a_failure_of_the_bucket_writes_one_line_with_no_identifier() {
    let fake = site();
    let id = stored(&fake, "30");
    assert!(fake.log.borrow().is_empty(), "no log line for a success");
    *fake.failing.borrow_mut() = Some(format!("the bucket failed on shares/{id}"));
    let answer = send(
        &fake,
        Sent::new("GET", &format!("/api/v1/shares/{id}"))
            .header("CF-Connecting-IP", "198.51.100.9")
            .header("User-Agent", "secret-agent"),
        NOW,
    );
    assert_eq!(
        (answer.status, code(&answer)),
        (500, "server-error".to_owned())
    );
    let log = fake.log.borrow();
    assert_eq!(log.len(), 1);
    assert_eq!(
        log[0],
        "GET /api/v1/shares/<id>: the bucket failed on shares/<id>"
    );
    for secret in [id.as_str(), "198.51.100.9", "secret-agent"] {
        assert!(!log[0].contains(secret), "{secret}");
    }
}

#[test]
fn the_scheduled_handler_deletes_each_expired_share_and_no_other() {
    let fake = site();
    let short: Vec<String> = (0..3).map(|_| stored(&fake, "1")).collect();
    let long: Vec<String> = (0..2).map(|_| stored(&fake, "2")).collect();
    fake.page.set(2);
    run(sweep(&fake, Some(NOW + 86_400)));
    let objects = fake.objects.borrow();
    for id in &short {
        assert!(!objects.contains_key(&format!("shares/{id}")));
    }
    for id in &long {
        assert!(objects.contains_key(&format!("shares/{id}")));
    }
    assert!(fake.log.borrow().is_empty());
}

#[test]
fn the_scheduled_handler_stops_after_40_calls() {
    let fake = site();
    for _ in 0..100 {
        stored(&fake, "1");
    }
    fake.page.set(1);
    fake.calls.set(0);
    run(sweep(&fake, Some(NOW + 86_400)));
    assert_eq!(fake.calls.get(), 40);
    assert_eq!(fake.objects.borrow().len(), 80);
    run(sweep(&fake, Some(NOW + 86_400)));
    assert_eq!(fake.objects.borrow().len(), 60);
}

#[test]
fn a_failure_of_the_scheduled_handler_is_one_line() {
    let fake = site();
    stored(&fake, "1");
    *fake.failing.borrow_mut() = Some("list failed".to_owned());
    run(sweep(&fake, Some(NOW + 86_400)));
    assert_eq!(*fake.log.borrow(), ["scheduled: list failed"]);
}
