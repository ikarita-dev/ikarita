//! The pages and the files of the service (14b, 14e): `GET /s/<id>`, the
//! files of a view at `/v/<version>/<file>`, and the pages `not-found`,
//! `no-page`, `stopped` and `service-error`. The pages and the files of the site are
//! in `site.rs`.

use ikarita_share::api;

use crate::answer::{self, Answer, HTML, IMMUTABLE, NO_STORE, SITE_POLICY};
use crate::platform::{Incoming, Limit, Platform, log_failure};
use crate::sender::sender;
use crate::share::{Share, key};

const PAGE_ROUTE: &str = "GET /s/<id>";

/// The files of a view (14b, "The views").
pub const VIEW_FILES: [&str; 6] = [
    "view.html",
    "ground.js",
    "view.css",
    "view.js",
    "phone.css",
    "phone.js",
];

/// The token of the date in `stopped.html` (14b).
const DATE_TOKEN: &str = "{{DATE}}";

/// The page of a failure when the page `service-error` itself is
/// missing.
const LAST_PAGE: &str = "<!doctype html><title>The map cannot be opened</title><p>The share service had an error. Load the page again later.</p>";

/// The content type of a file of the service by its extension.
fn content_type(file: &str) -> &'static str {
    match file.rsplit('.').next() {
        Some("html") => HTML,
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// A page of an error: `not-found` (a shared map that does not exist),
/// `no-page` (each other address), `stopped` or `service-error`, from
/// `assets/site/<name>.html`, with `Cache-Control: no-store` and the
/// content policy of the site (its fonts).
pub async fn error_page(
    platform: &impl Platform,
    name: &str,
    status: u16,
    date: Option<&str>,
) -> Answer {
    let bytes = match platform.asset(&format!("/site/{name}.html")).await {
        Ok(Some(asset)) => asset.bytes,
        Ok(None) => LAST_PAGE.as_bytes().to_vec(),
        Err(error) => {
            log_failure(platform, "page of an error", &error, None);
            LAST_PAGE.as_bytes().to_vec()
        }
    };
    let mut text = String::from_utf8_lossy(&bytes).into_owned();
    if let Some(date) = date {
        text = text.replace(DATE_TOKEN, &answer::escape(date));
    }
    Answer::new(status, Some(HTML), NO_STORE, text.into_bytes()).with_policy(SITE_POLICY)
}

/// `GET /s/<id>`: the view of the version of the share (14b).
pub async fn shared(
    platform: &impl Platform,
    request: &impl Incoming,
    id: &str,
    now: i64,
) -> Answer {
    if !api::is_id(id) {
        return error_page(platform, "not-found", 404, None).await;
    }
    let read_key = format!(
        "read:{}",
        sender(request.header("CF-Connecting-IP").as_deref())
    );
    match platform.limit(Limit::Read, &read_key).await {
        Ok(true) => {}
        Ok(false) => {
            return error_page(platform, "service-error", 429, None)
                .await
                .with("Retry-After", &api::RETRY_AFTER.to_string());
        }
        Err(error) => {
            log_failure(platform, PAGE_ROUTE, &error, None);
            return error_page(platform, "service-error", 500, None).await;
        }
    }
    let meta = match platform.head(&key(id)).await {
        Ok(Some(meta)) => meta,
        Ok(None) => return error_page(platform, "not-found", 404, None).await,
        Err(error) => {
            log_failure(platform, PAGE_ROUTE, &error, Some(id));
            return error_page(platform, "service-error", 500, None).await;
        }
    };
    let Some(share) = Share::read(&meta) else {
        log_failure(
            platform,
            PAGE_ROUTE,
            "the metadata of a share is not valid",
            None,
        );
        return error_page(platform, "service-error", 500, None).await;
    };
    if share.expired(now) {
        if let Err(error) = platform.delete(&key(id)).await {
            log_failure(platform, PAGE_ROUTE, &error, Some(id));
        }
        return error_page(platform, "stopped", 410, Some(share.date())).await;
    }
    match platform
        .asset(&format!("/v/{}/view.html", share.version))
        .await
    {
        Ok(Some(asset)) => Answer::new(200, Some(HTML), NO_STORE, asset.bytes),
        Ok(None) => error_page(platform, "service-error", 500, None).await,
        Err(error) => {
            log_failure(platform, PAGE_ROUTE, &error, None);
            error_page(platform, "service-error", 500, None).await
        }
    }
}

/// A file of the assets with its `Cache-Control`, or the page
/// `no-page`.
async fn file(platform: &impl Platform, path: &str, name: &str, cache: &str) -> Answer {
    match platform.asset(path).await {
        Ok(Some(asset)) => Answer::new(200, Some(content_type(name)), cache, asset.bytes),
        Ok(None) => error_page(platform, "no-page", 404, None).await,
        Err(error) => {
            log_failure(platform, "GET of a file", &error, None);
            error_page(platform, "service-error", 500, None).await
        }
    }
}

/// `GET /v/<version>/<file>`: one of the files of a view. A view
/// from before D1116 has no `phone.css` and no `phone.js`: they are `404`.
pub async fn view_file(platform: &impl Platform, version: &str, name: &str) -> Answer {
    if !api::is_version(version) || !VIEW_FILES.contains(&name) {
        return error_page(platform, "no-page", 404, None).await;
    }
    file(platform, &format!("/v/{version}/{name}"), name, IMMUTABLE).await
}
