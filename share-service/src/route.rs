//! The routes of the service (14b, "The API, version 1"), with no other
//! route: each request goes through `answer`, which gives each header of
//! the answer in one place (14e).

use ikarita_share::api::{PAGE_PREFIX, SHARES_ROUTE};

use crate::answer::{self, Answer};
use crate::platform::{Incoming, Platform, Settings};
use crate::{api, cors, pages, site};

/// The methods of a route that reads.
const READ: &str = "GET, HEAD";

/// The answer of one request. `HEAD` is answered as `GET`; the runtime
/// glue sends no body for it.
pub async fn answer(
    platform: &impl Platform,
    request: &mut impl Incoming,
    settings: &Settings,
) -> Answer {
    let Some(now) = settings.now else {
        platform.log("request: TEST_NOW_OFFSET is not a whole number");
        return answer::server_error();
    };
    let method = request.method().to_owned();
    let path = request.path().to_owned();
    let reads = method == "GET" || method == "HEAD";

    // A local page may write: `POST` and `DELETE` (D193).
    let local = cors::from_local_page(request, settings.local_pages);
    if path == SHARES_ROUTE {
        return match method.as_str() {
            "POST" => cors::allowed(api::post(platform, request, now).await, local),
            "OPTIONS" if local => cors::preflight("POST"),
            _ => answer::method(&method, "POST"),
        };
    }
    if let Some(id) = path
        .strip_prefix(SHARES_ROUTE)
        .and_then(|rest| rest.strip_prefix('/'))
    {
        return match method.as_str() {
            "GET" | "HEAD" => api::get(platform, request, id, now).await,
            "DELETE" => cors::allowed(api::delete(platform, request, id, now).await, local),
            "OPTIONS" if local => cors::preflight("DELETE"),
            _ => answer::method(&method, "GET, HEAD, DELETE"),
        };
    }
    if path == "/api" || path.starts_with("/api/") {
        return answer::error(404, "api-unknown", "The API has no such path.");
    }
    if let Some(id) = path.strip_prefix(PAGE_PREFIX) {
        if !reads {
            return answer::method(&method, READ);
        }
        return pages::shared(platform, request, id, now).await;
    }
    if let Some(page) = site::page_of(&path) {
        if !reads {
            return answer::method(&method, READ);
        }
        return site::page(platform, &page, &settings.report_address).await;
    }
    if path == "/guide" || path == "/docs" {
        if !reads {
            return answer::method(&method, READ);
        }
        return answer::moved(&format!("{path}/"));
    }
    if let Some((version, name)) = path
        .strip_prefix("/v/")
        .and_then(|rest| rest.split_once('/'))
    {
        if !reads {
            return answer::method(&method, READ);
        }
        return pages::view_file(platform, version, name).await;
    }
    // `/robots.txt`, `/sitemap.xml`, the install script and the two pages
    // for agents (30a, 30b) are files of the site at the top.
    let file = path
        .strip_prefix("/site/")
        .or_else(|| site::TOP_FILES.contains(&path.as_str()).then(|| &path[1..]));
    if let Some(name) = file {
        if !reads {
            return answer::method(&method, READ);
        }
        return site::file(platform, name).await;
    }
    pages::error_page(platform, "no-page", 404, None).await
}
