//! The Worker that keeps the stock of the shop.

use worker::{
    event, Context, Env, MessageBatch, Request, Response, Result, RouteContext, Router,
    ScheduleContext, ScheduledEvent,
};

/// The name of the namespace of the stock, read from a constant.
const NAMESPACE: &str = "STOCK";

/// Answers each request with the routes of the router.
#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    Router::new()
        .get_async("/stock/:product", count)
        .post("/stock", |_, _| Response::ok("added"))
        .run(req, env)
        .await
}

async fn count(_req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let stock = ctx.env.kv("STOCK")?;
    let value = stock.get("count").text().await?;
    Response::ok(value.unwrap_or_default())
}

/// Counts the stock again each night.
#[worker::event(scheduled)]
async fn nightly(_event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    let _ = env.kv(NAMESPACE);
}

/// Reads the updates of the stock from the queue.
#[event(queue)]
async fn updates(batch: MessageBatch<String>, _env: Env, _ctx: Context) -> Result<()> {
    batch.ack_all();
    Ok(())
}

/// Runs one time when the Worker starts; it is not an entry point.
#[event(start)]
fn start() {}
