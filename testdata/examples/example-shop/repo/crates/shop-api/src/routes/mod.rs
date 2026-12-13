//! The HTTP routes.

mod orders;
mod products;
mod refunds;

use axum::Router;

/// The router of the API: the routes of each module, joined.
pub fn router() -> Router {
    Router::new()
        .merge(orders::router())
        .merge(orders::read_router())
        .merge(products::router())
        .merge(refunds::router())
}
