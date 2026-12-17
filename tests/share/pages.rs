//! The pages of the service with `wrangler dev` (14b, 14e, D180): the view
//! of a share, the pages and the files of the site, and their headers.

use super::api::{assert_headers, assert_policy, store};
use super::http::Request;
use super::service::{OTHER_VERSION, Service, VERSION};

/// The content policy of the pages and the files of the site (D180).
const SITE_POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types 'none'";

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
        // The pages name the version in the address of the style and the
        // script (D201); the service reads only the path.
        concat!("/site/site.css?v=", env!("CARGO_PKG_VERSION")),
        concat!("/site/site.js?v=", env!("CARGO_PKG_VERSION")),
        "/site/fonts/dm-sans.woff2",
        "/robots.txt",
    ] {
        let answer = Request::new("GET", path).send(port);
        assert_eq!(answer.status, 200, "{path}");
        assert_policy(&answer, "public, max-age=3600", SITE_POLICY);
    }
    for (path, file) in [
        ("/s/AAAAAAAAAAAAAAAAAAAAAA", "not-found"),
        ("/s/short", "not-found"),
        ("/nothing", "no-page"),
        ("/v/9.9.9/view.html", "no-page"),
        ("/site/home.html", "no-page"),
        ("/guide/none", "no-page"),
    ] {
        let answer = Request::new("GET", path).send(port);
        assert_eq!(answer.status, 404, "{path}");
        let page =
            std::fs::read(Service::assets().join(format!("site/{file}.html"))).expect("the page");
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
