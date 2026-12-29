//! The unit tests of the pages and the files of the site (D180, 14e "The
//! pages of the service"; 14f "Tests", 2).

use crate::api_tests::{NOW, send, settings, stored};
use crate::fake::{Sent, run};
use crate::pages_tests::{body, site};
use crate::platform::Settings;
use crate::route::answer;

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
        local_pages: true,
    };
    let page = run(answer(&fake, &mut Sent::new("GET", "/privacy"), &empty));
    assert_eq!(
        body(&page),
        "<p>privacy</p><p>The operator of this share service gave no address to report a shared map.</p><p>end</p>"
    );
}

/// Each page of the site and the runbook name the page for agents that
/// covers them (llmstxt.org, D696). A shared map does not.
#[test]
fn a_page_names_llms_txt_in_the_header_link() {
    let fake = site();
    for path in ["/", "/privacy", "/guide/", "/docs/commands", "/setup.md"] {
        let answer = send(&fake, Sent::new("GET", path), NOW);
        assert_eq!(
            answer.header("Link"),
            Some("</llms.txt>; rel=\"describedby\"; type=\"text/plain\""),
            "{path}"
        );
    }
    let id = stored(&fake, "30");
    for path in ["/llms.txt", "/site/site.css", &format!("/s/{id}")] {
        let answer = send(&fake, Sent::new("GET", path), NOW);
        assert_eq!(
            (answer.status, answer.header("Link")),
            (200, None),
            "{path}"
        );
    }
}

#[test]
fn the_pages_and_the_files_of_the_site_have_their_routes() {
    let fake = site();
    for (path, text, kind) in [
        ("/", "home page", "text/html; charset=utf-8"),
        ("/guide/", "start page", "text/html; charset=utf-8"),
        (
            "/docs/commands",
            "commands page",
            "text/html; charset=utf-8",
        ),
        ("/example", "example page", "text/html; charset=utf-8"),
        ("/example/rails", "rails page", "text/html; charset=utf-8"),
        ("/examples", "examples page", "text/html; charset=utf-8"),
        (
            "/examples/docs-rs",
            "docs.rs page",
            "text/html; charset=utf-8",
        ),
        ("/site/fonts/dm-sans.woff2", "font", "font/woff2"),
        ("/robots.txt", "robots", "text/plain; charset=utf-8"),
        // The install script and the page for agents (30a, D539).
        ("/install.sh", "install script", "text/plain; charset=utf-8"),
        (
            "/site/install.sh",
            "install script",
            "text/plain; charset=utf-8",
        ),
        ("/llms.txt", "llms", "text/plain; charset=utf-8"),
        ("/site/llms.txt", "llms", "text/plain; charset=utf-8"),
        // The runbook for an agent and the sitemap (30b, D690, D696).
        ("/setup.md", "setup", "text/markdown; charset=utf-8"),
        ("/site/setup.md", "setup", "text/markdown; charset=utf-8"),
        ("/sitemap.xml", "sitemap", "application/xml; charset=utf-8"),
    ] {
        let answer = send(&fake, Sent::new("GET", path), NOW);
        assert_eq!(
            (answer.status, body(&answer)),
            (200, text.to_owned()),
            "{path}"
        );
        assert_eq!(answer.header("Content-Type"), Some(kind), "{path}");
    }
    for (path, to) in [
        ("/guide", "/guide/"),
        ("/docs", "/docs/"),
        ("/guide/commands", "/docs/commands"),
        ("/guide/shared-links", "/docs/shared-links"),
    ] {
        let moved = send(&fake, Sent::new("GET", path), NOW);
        assert_eq!(moved.status, 301);
        assert_eq!(moved.header("Location"), Some(to));
    }
    for path in [
        "/guide/read-the-map",
        "/guide/start",
        "/site/guide/start.html",
        "/site/example.html",
        "/site/examples/docs-rs.html",
        "/examples/none",
        "/site/fonts/../site.css",
        "/site/fonts/none.woff2",
        "/robots",
        "/install",
        "/guide/install.sh",
        "/setup",
        "/guide/setup.md",
    ] {
        let answer = send(&fake, Sent::new("GET", path), NOW);
        assert_eq!(
            (answer.status, body(&answer)),
            (404, "no-page page".to_owned()),
            "{path}"
        );
    }
    let post = send(&fake, Sent::new("POST", "/privacy"), NOW);
    assert_eq!(post.status, 405);
}
