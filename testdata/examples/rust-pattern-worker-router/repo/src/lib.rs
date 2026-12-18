//! The Worker that keeps the items.

use worker::{event, Context, Env, Request, Response, Result, RouteContext, Router};

mod admin;
mod items;

use items::create;

/// The path of the items, in a constant.
const ITEMS_PATH: &str = "/api/items";

/// Answers each request with the routes of the router.
#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    Router::new()
        .get_async("/api/items", items::list)
        .post_async("/api/items", create)
        .get_async("/api/items/:id", items::show)
        .delete("/api/items/:id", |_, _| Response::empty())
        .on_async("/health", health)
        .get_async(ITEMS_PATH, items::list)
        .run(req, env)
        .await
}

async fn health(_req: Request, _ctx: RouteContext<()>) -> Result<Response> {
    Response::ok("ok")
}
