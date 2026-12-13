//! The routes of the API.
mod admin;
mod orders;
mod products;
use crate::AppState;
use axum::{routing::get, Router};
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/products", get(products::list).post(products::create))
        .nest("/orders", Router::new().route("/{id}", get(orders::show)))
        .nest("/admin", admin::router())
}
