//! The HTTP API of the shop.

mod routes;

pub use routes::router;

/// The state that each handler reads.
#[derive(Clone, Default)]
pub struct AppState;
