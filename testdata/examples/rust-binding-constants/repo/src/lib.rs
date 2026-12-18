//! The Worker that keeps the files.

use worker::{event, Context, Env, Request, Response, Result};

mod bad;
mod cache;
mod config;
mod files;

pub use config::FILES as REEXPORTED;

/// The binding of the database, in a constant.
const DB_BINDING: &str = "DB";

/// The binding of the queue, in a static.
static JOBS: &str = "JOBS";

/// Answers each request.
#[event(fetch)]
async fn fetch(_req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let _db = env.d1(DB_BINDING)?;
    let _jobs = env.queue(&JOBS)?;
    Response::ok("files")
}
