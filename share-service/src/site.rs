//! The pages and the files of the site (D180, 14e "The pages of the
//! service"): `/`, `/privacy`, the guide at `/guide/` and
//! `/guide/<page>`, the Docs at `/docs/` and `/docs/<page>`, the live maps at `/example` and
//! `/example/rails`, the page Examples at `/examples` with its maps at
//! `/examples/<name>`, `/robots.txt`,
//! `/sitemap.xml`, the install script at `/install.sh`, the pages for
//! agents at `/llms.txt` and `/setup.md`, and the files at `/site/<path>`. A page of the site is a file of
//! `assets/site/`; its route is its only address.

use crate::answer::{self, Answer, EXAMPLE_POLICY, HOME_POLICY, HTML, ONE_HOUR, SITE_POLICY};
use crate::pages::error_page;
use crate::platform::{Platform, log_failure};

/// The token of the report section of the privacy page (14f, "Abuse").
const REPORT_TOKEN: &str = "{{REPORT}}";

/// The files of the site that are also at the top of the service.
pub const TOP_FILES: [&str; 5] = [
    "/robots.txt",
    "/sitemap.xml",
    "/install.sh",
    "/llms.txt",
    "/setup.md",
];

/// The pages of the older reference with one new place (39a): their
/// sections keep their names, and a browser keeps the part after `#`.
const MOVED: [&str; 3] = ["commands", "how-it-works", "shared-links"];

/// The new address of a page that moved, or `None`: the first page of each
/// door without its last `/`, and the pages of `MOVED`.
#[must_use]
pub fn moved_to(path: &str) -> Option<String> {
    if path == "/guide" || path == "/docs" {
        return Some(format!("{path}/"));
    }
    let name = path.strip_prefix("/guide/")?;
    MOVED.contains(&name).then(|| format!("/docs/{name}"))
}

/// The header `Link` of a page of the site and of `/setup.md`: the page for
/// agents that covers them, as llmstxt.org recommends (D696).
const DESCRIBED_BY: (&str, &str) = (
    "Link",
    "</llms.txt>; rel=\"describedby\"; type=\"text/plain\"",
);

/// A page of the site: the file under `assets/site/` and its content
/// policy.
#[derive(Debug, PartialEq, Eq)]
pub struct Page {
    pub file: String,
    pub policy: &'static str,
}

/// The page of a path, or `None` when the path is not a page of the site.
#[must_use]
pub fn page_of(path: &str) -> Option<Page> {
    let page = |file: &str, policy| {
        Some(Page {
            file: file.to_owned(),
            policy,
        })
    };
    match path {
        "/" => page("home.html", HOME_POLICY),
        "/examples" => page("examples.html", SITE_POLICY),
        "/privacy" => page("privacy.html", SITE_POLICY),
        "/guide/" => page("guide/start.html", SITE_POLICY),
        "/docs/" => page("docs/index.html", SITE_POLICY),
        "/example" => page("example.html", EXAMPLE_POLICY),
        "/example/rails" => page("example-rails.html", EXAMPLE_POLICY),
        _ => {
            if let Some(name) = path.strip_prefix("/examples/") {
                return is_slug(name)
                    .then(|| page(&format!("examples/{name}.html"), EXAMPLE_POLICY))
                    .flatten();
            }
            // The first page of a door has only the address of its folder.
            let (door, first, name) = [("guide", "start"), ("docs", "index")]
                .into_iter()
                .find_map(|(door, first)| {
                    let name = path
                        .strip_prefix('/')?
                        .strip_prefix(door)?
                        .strip_prefix('/')?;
                    Some((door, first, name))
                })?;
            (is_slug(name) && name != first)
                .then(|| page(&format!("{door}/{name}.html"), SITE_POLICY))
                .flatten()
        }
    }
}

/// A name of a page of the guide, of the Docs or of the map of a project: 1 to 40
/// characters of `a-z` and `-`.
fn is_slug(name: &str) -> bool {
    (1..=40).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
}

/// The report section of the privacy page, from `REPORT_ADDRESS`.
fn report_line(address: &str) -> String {
    let address = address.trim();
    if address.is_empty() {
        return "<p>The operator of this share service gave no address to report a shared map.</p>"
            .to_owned();
    }
    let address = answer::escape(address);
    format!(
        "<p class=\"report\">To report a shared map, write to <a href=\"mailto:{address}\">{address}</a> with its complete link.</p>"
    )
}

/// A page of the site, with the report section in place of its token.
/// A missing page is the page `no-page`.
pub async fn page(platform: &impl Platform, page: &Page, report_address: &str) -> Answer {
    match platform.asset(&format!("/site/{}", page.file)).await {
        Ok(Some(asset)) => {
            let text = String::from_utf8_lossy(&asset.bytes)
                .replace(REPORT_TOKEN, &report_line(report_address));
            Answer::new(200, Some(HTML), ONE_HOUR, text.into_bytes())
                .with_policy(page.policy)
                .with(DESCRIBED_BY.0, DESCRIBED_BY.1)
        }
        Ok(None) => error_page(platform, "no-page", 404, None).await,
        Err(error) => {
            log_failure(platform, "GET of a page of the site", &error, None);
            error_page(platform, "service-error", 500, None).await
        }
    }
}

/// The content type of a file of the site by its extension, or `None`
/// for a file that `/site/` does not serve (a page has only its route).
fn file_type(name: &str) -> Option<&'static str> {
    match name.rsplit('.').next()? {
        "css" => Some("text/css; charset=utf-8"),
        "js" => Some("text/javascript; charset=utf-8"),
        "woff2" => Some("font/woff2"),
        "webp" => Some("image/webp"),
        "png" => Some("image/png"),
        "svg" => Some("image/svg+xml"),
        // The install script is text: a browser shows it (30a).
        "txt" | "sh" => Some("text/plain; charset=utf-8"),
        // The runbook for an agent (30b).
        "md" => Some("text/markdown; charset=utf-8"),
        "xml" => Some("application/xml; charset=utf-8"),
        _ => None,
    }
}

/// A path under `/site/`: segments of `a-z`, `A-Z`, `0-9`, `-`, `_` and
/// `.`, none empty and none that starts with a dot.
fn is_site_path(path: &str) -> bool {
    path.len() <= 80
        && path.split('/').all(|segment| {
            !segment.is_empty()
                && !segment.starts_with('.')
                && segment
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
        })
}

/// `GET /site/<path>` (the style, the script, the fonts, their licence
/// texts, the pictures and the icon), and `GET` of each of `TOP_FILES`
/// (30a, 30b).
pub async fn file(platform: &impl Platform, path: &str) -> Answer {
    let Some(kind) = file_type(path).filter(|_| is_site_path(path)) else {
        return error_page(platform, "no-page", 404, None).await;
    };
    match platform.asset(&format!("/site/{path}")).await {
        Ok(Some(asset)) => {
            let answer =
                Answer::new(200, Some(kind), ONE_HOUR, asset.bytes).with_policy(SITE_POLICY);
            if path == "setup.md" {
                return answer.with(DESCRIBED_BY.0, DESCRIBED_BY.1);
            }
            answer
        }
        Ok(None) => error_page(platform, "no-page", 404, None).await,
        Err(error) => {
            log_failure(platform, "GET of a file", &error, None);
            error_page(platform, "service-error", 500, None).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Page, is_site_path, page_of};
    use crate::answer::{EXAMPLE_POLICY, HOME_POLICY, SITE_POLICY};

    #[test]
    fn each_route_of_the_site_has_its_page_and_its_policy() {
        let page = |file: &str, policy| {
            Some(Page {
                file: file.to_owned(),
                policy,
            })
        };
        assert_eq!(page_of("/"), page("home.html", HOME_POLICY));
        assert_eq!(page_of("/privacy"), page("privacy.html", SITE_POLICY));
        assert_eq!(page_of("/guide/"), page("guide/start.html", SITE_POLICY));
        assert_eq!(
            page_of("/guide/read-the-map"),
            page("guide/read-the-map.html", SITE_POLICY)
        );
        assert_eq!(page_of("/docs/"), page("docs/index.html", SITE_POLICY));
        assert_eq!(page_of("/docs/ruby"), page("docs/ruby.html", SITE_POLICY));
        assert_eq!(page_of("/examples"), page("examples.html", SITE_POLICY));
        assert_eq!(
            page_of("/examples/docs-rs"),
            page("examples/docs-rs.html", EXAMPLE_POLICY)
        );
        assert_eq!(page_of("/example"), page("example.html", EXAMPLE_POLICY));
        assert_eq!(
            page_of("/example/rails"),
            page("example-rails.html", EXAMPLE_POLICY)
        );
        for other in [
            "/guide",
            "/guide/start",
            "/docs",
            "/docs/index",
            "/docs/a/b",
            "",
            "/guide/Read",
            "/guide/a/b",
            "/guide/../home",
            "/guide/x.html",
            "/privacy/",
            "/home.html",
            "/example/",
            "/example/next",
            "/examples/",
            "/examples/a/b",
            "/examples/docs.rs",
        ] {
            assert_eq!(page_of(other), None, "{other}");
        }
    }

    #[test]
    fn a_path_of_the_site_has_no_dot_segment() {
        assert!(is_site_path("fonts/dm-sans.woff2"));
        assert!(is_site_path("site.css"));
        for bad in [
            "",
            "../x.css",
            "fonts/../x.css",
            "a//b.css",
            ".x.css",
            "a b.css",
        ] {
            assert!(!is_site_path(bad), "{bad}");
        }
    }
}
