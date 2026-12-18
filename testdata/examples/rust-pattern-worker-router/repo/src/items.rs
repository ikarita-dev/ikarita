//! Lists, adds and shows the items.

use worker::{Request, Response, Result, RouteContext};

/// Lists the items.
pub async fn list(_req: Request, _ctx: RouteContext<()>) -> Result<Response> {
    Response::ok("[]")
}

/// Adds an item.
pub async fn create(_req: Request, _ctx: RouteContext<()>) -> Result<Response> {
    Response::ok("added")
}

/// Shows one item.
pub async fn show(_req: Request, ctx: RouteContext<()>) -> Result<Response> {
    Response::ok(ctx.param("id").cloned().unwrap_or_default())
}
