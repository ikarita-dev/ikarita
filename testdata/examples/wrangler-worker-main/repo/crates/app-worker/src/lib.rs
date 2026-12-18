//! The Worker of the app.

use worker::{event, Context, Env, Request, Response, Result};

mod items;

/// Answers each request.
#[event(fetch)]
async fn fetch(_req: Request, env: Env, _ctx: Context) -> Result<Response> {
    items::count(&env)?;
    Response::ok("app")
}
