//! The Worker A: it writes the events of each request into its database.

use worker::{event, Context, Env, Request, Response, Result};

#[event(fetch)]
async fn fetch(_request: Request, env: Env, _context: Context) -> Result<Response> {
    let database = env.d1("DB")?;
    database.prepare("INSERT INTO events (at) VALUES (1)").run().await?;
    env.queue("EVENTS")?.send("one").await?;
    Response::ok("done")
}
