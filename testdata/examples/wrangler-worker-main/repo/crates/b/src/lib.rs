//! The Worker b, made from the classic template.

use worker::{event, Context, Env, Request, Response, Result};

/// Answers each request.
#[event(fetch)]
async fn fetch(_req: Request, env: Env, _ctx: Context) -> Result<Response> {
    lib::open(&env)?;
    Response::ok("b")
}
