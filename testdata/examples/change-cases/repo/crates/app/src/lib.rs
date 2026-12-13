//! The Worker of the app. It answers the requests and runs the jobs.

mod jobs;
mod pages;

use axum::routing::get;
use axum::Router;
use worker::{event, Context, Env, HttpRequest, Result};

/// The routes of the app.
pub fn router() -> Router {
    Router::new().route("/health", get(status))
}

/// Says that the app runs.
async fn status() -> &'static str {
    "ok"
}

/// The handler of each request.
#[event(fetch)]
async fn fetch(request: HttpRequest, env: Env, _ctx: Context) -> Result<axum::http::Response<axum::body::Body>> {
    let _db = env.d1("DB")?;
    let _ = request;
    Ok(axum::http::Response::new(axum::body::Body::empty()))
}
