//! The Worker of the administrators, deployed from deploy/admin.

use worker::{event, Context, Env, Request, Response, Result};

/// Answers each request.
#[event(fetch)]
async fn fetch(_req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let _db = env.d1("DB")?;
    Response::ok("admin")
}
