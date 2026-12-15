//! The pages and the files of the service (14b, 14e): `GET /s/<id>`, the
//! files of a view at `/v/<version>/<file>`, the home page `/`, the files
//! of the site at `/site/<file>`, and the pages `not-found`, `stopped` and
//! `service-error`.

use ikarita_share::api;

use crate::answer::{self, Answer, HTML, IMMUTABLE, NO_STORE, ONE_HOUR};
use crate::platform::{Incoming, Limit, Platform, log_failure};
use crate::sender::sender;
use crate::share::{Share, key};

const PAGE_ROUTE: &str = "GET /s/<id>";

/// The files of a view (14b, "The views").
pub const VIEW_FILES: [&str; 4] = ["view.html", "ground.js", "view.css", "view.js"];

/// The files of the site that `/site/<file>` serves.
pub const SITE_FILES: [&str; 2] = ["site.css", "site.js"];

/// The token of the date in `stopped.html` (14b).
const DATE_TOKEN: &str = "{{DATE}}";
/// The token of the report line in `home.html` (14f).
const REPORT_TOKEN: &str = "{{REPORT}}";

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

/// A page of an error: `not-found`, `stopped` or `service-error`, from
/// `assets/site/<name>.html`, with `Cache-Control: no-store`.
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
    Answer::new(status, Some(HTML), NO_STORE, text.into_bytes())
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
/// `not-found`.
async fn file(platform: &impl Platform, path: &str, name: &str, cache: &str) -> Answer {
    match platform.asset(path).await {
        Ok(Some(asset)) => Answer::new(200, Some(content_type(name)), cache, asset.bytes),
        Ok(None) => error_page(platform, "not-found", 404, None).await,
        Err(error) => {
            log_failure(platform, "GET of a file", &error, None);
            error_page(platform, "service-error", 500, None).await
        }
    }
}

/// `GET /v/<version>/<file>`: one of the four files of a view.
pub async fn view_file(platform: &impl Platform, version: &str, name: &str) -> Answer {
    if !api::is_version(version) || !VIEW_FILES.contains(&name) {
        return error_page(platform, "not-found", 404, None).await;
    }
    file(platform, &format!("/v/{version}/{name}"), name, IMMUTABLE).await
}

/// `GET /site/<file>`: the style and the script of the site.
pub async fn site_file(platform: &impl Platform, name: &str) -> Answer {
    if !SITE_FILES.contains(&name) {
        return error_page(platform, "not-found", 404, None).await;
    }
    file(platform, &format!("/site/{name}"), name, ONE_HOUR).await
}

/// The report line of the home page (14f, "Abuse"), or nothing with an
/// empty `REPORT_ADDRESS`.
fn report_line(address: &str) -> String {
    let address = address.trim();
    if address.is_empty() {
        return String::new();
    }
    let address = answer::escape(address);
    format!(
        "<p class=\"report\">To report a shared map, write to <a href=\"mailto:{address}\">{address}</a> with its complete link.</p>"
    )
}

/// `GET /`: the home page, with the report line.
pub async fn home(platform: &impl Platform, report_address: &str) -> Answer {
    match platform.asset("/site/home.html").await {
        Ok(Some(asset)) => {
            let text = String::from_utf8_lossy(&asset.bytes)
                .replace(REPORT_TOKEN, &report_line(report_address));
            Answer::new(200, Some(HTML), ONE_HOUR, text.into_bytes())
        }
        Ok(None) => error_page(platform, "service-error", 500, None).await,
        Err(error) => {
            log_failure(platform, "GET /", &error, None);
            error_page(platform, "service-error", 500, None).await
        }
    }
}
