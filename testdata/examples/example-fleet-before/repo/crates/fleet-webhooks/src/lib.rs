//! Receives the calls of the partners and turns them into events.

pub mod routes;
pub mod handlers;
pub mod state;
pub mod auth;
pub mod error;

/// One value of `fleet-webhooks`.
pub struct Unit;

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
