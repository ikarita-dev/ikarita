//! The seam between the rules of the service and the Workers runtime: the
//! bucket `SHARES`, the three rate limiting bindings, the assets `ASSETS`,
//! the random source and the log. `cloudflare.rs` gives the real one; the
//! unit tests give a stand-in that counts exactly and can fail.

use std::collections::BTreeMap;

/// The custom metadata of a stored share (14b, "The stored object").
pub type Meta = BTreeMap<String, String>;

/// One page of a list of the bucket: the keys under `shares/` with their
/// metadata, and the cursor of the next page.
pub struct Listing {
    pub items: Vec<(String, Meta)>,
    pub cursor: Option<String>,
}

/// A file of the assets: its bytes.
pub struct Asset {
    pub bytes: Vec<u8>,
}

/// The rate limiting bindings (14b, "The limit of requests").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    Post,
    Read,
    AllPosts,
}

impl Limit {
    /// The name of the binding in `wrangler.toml`.
    pub fn binding(self) -> &'static str {
        match self {
            Limit::Post => "POST_LIMIT",
            Limit::Read => "READ_LIMIT",
            Limit::AllPosts => "ALL_POSTS",
        }
    }
}

/// What the service needs from the runtime. Each error is a text for the
/// log of a failure (14f).
pub(crate) trait Platform {
    async fn put(&self, key: &str, body: Vec<u8>, meta: &Meta) -> Result<(), String>;
    async fn get(&self, key: &str) -> Result<Option<(Meta, Vec<u8>)>, String>;
    async fn head(&self, key: &str) -> Result<Option<Meta>, String>;
    async fn delete(&self, key: &str) -> Result<(), String>;
    /// One page of at most 1000 keys under `shares/`, with their custom
    /// metadata.
    async fn list(&self, cursor: Option<String>) -> Result<Listing, String>;
    async fn delete_many(&self, keys: Vec<String>) -> Result<(), String>;
    /// True when the binding allows one more request for the key.
    async fn limit(&self, limit: Limit, key: &str) -> Result<bool, String>;
    /// A file of the assets by its path (`/v/<v>/view.html`), or `None`.
    async fn asset(&self, path: &str) -> Result<Option<Asset>, String>;
    /// 16 random bytes.
    fn random(&self) -> Result<[u8; 16], String>;
    /// Writes one line to the log of the Worker.
    fn log(&self, line: &str);
}

/// A request as the service reads it. The body is read only after the
/// checks of its headers (14b, "POST /api/v1/shares").
pub(crate) trait Incoming {
    fn method(&self) -> &str;
    fn path(&self) -> &str;
    /// The scheme, host and port of the request.
    fn origin(&self) -> &str;
    /// The value of a header, by its name in any case.
    fn header(&self, name: &str) -> Option<String>;
    async fn body(&mut self) -> Result<Vec<u8>, String>;
}

/// The settings of one request: the time of the service, the report
/// address, and whether the service answers a local page.
pub struct Settings {
    /// The time of the service in whole seconds since the Unix epoch, or
    /// `None` when `TEST_NOW_OFFSET` is not a whole number (14b, "The time
    /// of the service").
    pub now: Option<i64>,
    pub report_address: String,
    /// True when the variable `LOCAL_PAGES` is `on`: the write routes of
    /// the API answer a page of a file (D193).
    pub local_pages: bool,
}

/// The time of the service: the time of the runtime plus the offset of
/// `TEST_NOW_OFFSET` (absent: 0). `None` for an offset that is not a whole
/// number.
pub fn service_now(runtime_seconds: i64, offset: Option<&str>) -> Option<i64> {
    let Some(text) = offset else {
        return Some(runtime_seconds);
    };
    let digits = text.strip_prefix('-').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    runtime_seconds.checked_add(text.parse::<i64>().ok()?)
}

/// Writes the line of a failure of the service itself (14f, "The log"):
/// the route and the error, with no identifier.
pub(crate) fn log_failure(platform: &impl Platform, route: &str, error: &str, id: Option<&str>) {
    let error = match id {
        Some(id) if !id.is_empty() => error.replace(id, "<id>"),
        _ => error.to_owned(),
    };
    platform.log(&format!("{route}: {error}"));
}
