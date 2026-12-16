//! The real platform: the bindings of `wrangler.toml` in the Workers
//! runtime (14b, "The parts of the service"), and the request and the
//! answer of the runtime.

use std::collections::HashMap;

use worker::{Bucket, Env, Fetcher, Headers, Include, Request, Response};

use crate::answer::Answer;
use crate::platform::{Asset, Incoming, Limit, Listing, Meta, Platform, Settings, service_now};

/// The address under which the Worker asks its own assets for a file.
const ASSETS_ORIGIN: &str = "https://assets.invalid";

/// The bindings of one request.
pub struct Cloudflare {
    env: Env,
}

impl Cloudflare {
    pub fn new(env: Env) -> Cloudflare {
        Cloudflare { env }
    }

    fn bucket(&self) -> Result<Bucket, String> {
        self.env.bucket("SHARES").map_err(|error| error.to_string())
    }

    fn assets(&self) -> Result<Fetcher, String> {
        self.env.assets("ASSETS").map_err(|error| error.to_string())
    }

    /// The time of the service, the report address and the answers to a
    /// local page (14b, 14f).
    pub fn settings(&self) -> Settings {
        let runtime = i64::try_from(worker::Date::now().as_millis() / 1000).unwrap_or(i64::MAX);
        let offset = self
            .env
            .var("TEST_NOW_OFFSET")
            .ok()
            .map(|var| var.to_string());
        let report_address = self
            .env
            .var("REPORT_ADDRESS")
            .map(|var| var.to_string())
            .unwrap_or_default();
        let local_pages = self
            .env
            .var("LOCAL_PAGES")
            .is_ok_and(|var| var.to_string() == "on");
        Settings {
            now: service_now(runtime, offset.as_deref()),
            report_address,
            local_pages,
        }
    }
}

fn text(error: worker::Error) -> String {
    error.to_string()
}

fn meta_of(object: &worker::Object) -> Result<Meta, String> {
    Ok(object
        .custom_metadata()
        .map_err(text)?
        .into_iter()
        .collect())
}

impl Platform for Cloudflare {
    async fn put(&self, key: &str, body: Vec<u8>, meta: &Meta) -> Result<(), String> {
        let custom: HashMap<String, String> = meta.clone().into_iter().collect();
        self.bucket()?
            .put(key, body)
            .http_metadata(worker::HttpMetadata {
                content_type: Some("application/octet-stream".to_owned()),
                ..Default::default()
            })
            .custom_metadata(custom)
            .execute()
            .await
            .map(|_| ())
            .map_err(text)
    }

    async fn get(&self, key: &str) -> Result<Option<(Meta, Vec<u8>)>, String> {
        let Some(object) = self.bucket()?.get(key).execute().await.map_err(text)? else {
            return Ok(None);
        };
        let meta = meta_of(&object)?;
        let bytes = match object.body() {
            Some(body) => body.bytes().await.map_err(text)?,
            None => Vec::new(),
        };
        Ok(Some((meta, bytes)))
    }

    async fn head(&self, key: &str) -> Result<Option<Meta>, String> {
        match self.bucket()?.head(key).await.map_err(text)? {
            Some(object) => Ok(Some(meta_of(&object)?)),
            None => Ok(None),
        }
    }

    async fn delete(&self, key: &str) -> Result<(), String> {
        self.bucket()?.delete(key).await.map_err(text)
    }

    async fn list(&self, cursor: Option<String>) -> Result<Listing, String> {
        let bucket = self.bucket()?;
        let mut list = bucket
            .list()
            .prefix("shares/")
            .limit(1000)
            .include(vec![Include::CustomMetadata]);
        if let Some(cursor) = cursor {
            list = list.cursor(cursor);
        }
        let objects = list.execute().await.map_err(text)?;
        let mut items = Vec::new();
        for object in objects.objects() {
            items.push((object.key(), meta_of(&object)?));
        }
        let cursor = if objects.truncated() {
            objects.cursor()
        } else {
            None
        };
        Ok(Listing { items, cursor })
    }

    async fn delete_many(&self, keys: Vec<String>) -> Result<(), String> {
        self.bucket()?.delete_multiple(keys).await.map_err(text)
    }

    async fn limit(&self, limit: Limit, key: &str) -> Result<bool, String> {
        let binding = self.env.rate_limiter(limit.binding()).map_err(text)?;
        Ok(binding.limit(key.to_owned()).await.map_err(text)?.success)
    }

    async fn asset(&self, path: &str) -> Result<Option<Asset>, String> {
        let mut response = self
            .assets()?
            .fetch(format!("{ASSETS_ORIGIN}{path}"), None)
            .await
            .map_err(text)?;
        match response.status_code() {
            200 => Ok(Some(Asset {
                bytes: response.bytes().await.map_err(text)?,
            })),
            404 => Ok(None),
            status => Err(format!("the assets answered {status}")),
        }
    }

    fn random(&self) -> Result<[u8; 16], String> {
        let mut bytes = [0u8; 16];
        getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
        Ok(bytes)
    }

    fn log(&self, line: &str) {
        worker::console_error!("{line}");
    }
}

/// A request of the runtime.
pub struct Received {
    request: Request,
    method: String,
    path: String,
    origin: String,
}

impl Received {
    pub fn new(request: Request) -> Received {
        let method = request.method().to_string();
        let path = request.path();
        let origin = request
            .url()
            .map(|url| url.origin().ascii_serialization())
            .unwrap_or_default();
        Received {
            request,
            method,
            path,
            origin,
        }
    }

    /// True for `HEAD`, which is answered as `GET` with no body (14b).
    pub fn method_is_head(&self) -> bool {
        self.method == "HEAD"
    }
}

impl Incoming for Received {
    fn method(&self) -> &str {
        &self.method
    }

    fn path(&self) -> &str {
        &self.path
    }

    fn origin(&self) -> &str {
        &self.origin
    }

    fn header(&self, name: &str) -> Option<String> {
        self.request.headers().get(name).ok().flatten()
    }

    async fn body(&mut self) -> Result<Vec<u8>, String> {
        self.request.bytes().await.map_err(text)
    }
}

/// The answer as a response of the runtime; `HEAD` has no body.
pub fn response(answer: Answer, head: bool) -> worker::Result<Response> {
    let headers = Headers::new();
    for (name, value) in &answer.headers {
        headers.append(name, value)?;
    }
    let response = if head || answer.body.is_empty() {
        Response::empty()?
    } else {
        Response::from_bytes(answer.body)?
    };
    Ok(response.with_status(answer.status).with_headers(headers))
}
