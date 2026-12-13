//! The public API of the shop. It answers each request from the web shop
//! and from agents, checks who the caller is, and gives the work to
//! `shop-core`.
//!
//! # Bindings
//!
//! The Worker reads the bucket `FILES`.

mod auth;
mod error;
mod mcp;
mod routes;
mod state;

use axum::{body::Body, http::Response};
use tower_service::Service;
use worker::{event, Context, Env, HttpRequest, Result};

/// Says if the request asks for a file of the bucket.
fn wants_file(request: &HttpRequest) -> bool {
    request.uri().path().starts_with("/files/")
}

/// The key of a file in the bucket.
fn file_key(request: &HttpRequest) -> String {
    request.uri().path().trim_start_matches("/files/").to_owned()
}

/// The handler of each request: a file of the bucket, or a route of the
/// API.
#[event(fetch)]
async fn fetch(request: HttpRequest, env: Env, _ctx: Context) -> Result<Response<Body>> {
    if wants_file(&request) {
        return file(&request, &env).await;
    }
    Ok(routes::router().call(request).await?)
}

async fn file(request: &HttpRequest, env: &Env) -> Result<Response<Body>> {
    let bucket = env.bucket("FILES")?;
    let object = bucket.get(file_key(request)).execute().await?;
    let bytes = match object {
        Some(object) => object.body().map(|body| body.bytes()),
        None => None,
    };
    let body = match bytes {
        Some(bytes) => Body::from(bytes.await?),
        None => Body::empty(),
    };
    Ok(Response::new(body))
}
