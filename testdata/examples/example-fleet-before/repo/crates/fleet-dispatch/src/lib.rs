//! Gives each new trip to a free driver.

pub mod routes;
pub mod handlers;
pub mod state;
pub mod auth;
pub mod error;
pub mod jobs;

/// One value of `fleet-dispatch`.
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
