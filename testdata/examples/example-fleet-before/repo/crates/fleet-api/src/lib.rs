//! Answers the requests of the fleet app and of the partners.

pub mod routes;
pub mod handlers;
pub mod state;
pub mod auth;

/// One value of `fleet-api`.
pub struct Unit;

/// The version of the answers of the API.
pub const VERSION: &str = "1";

/// Answers each request.
#[worker::event(fetch)]
async fn fetch(
    _req: worker::Request,
    env: worker::Env,
    _ctx: worker::Context,
) -> worker::Result<worker::Response> {
    handlers::open(&env);
    worker::Response::ok("ok")
}
