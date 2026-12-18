//! The pages of the administrators.

use worker::{Request, Response, Result, RouteContext, Router};

/// Adds the route of the administrators to a router.
pub fn add(r: Router<()>) -> Router<()> {
    r.get("/admin", show)
}

fn show(_req: Request, _ctx: RouteContext<()>) -> Result<Response> {
    Response::ok("admin")
}
