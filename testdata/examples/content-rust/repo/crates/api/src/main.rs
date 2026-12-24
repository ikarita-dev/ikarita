//! The server of the garden.
#![doc = include_str!("../README.md")]

mod plants;

use axum::{Router, routing::get};
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/plants/{name}", get(plants::show))
        .route("/tips", get(guide::tips))
        .nest_service("/assets", ServeDir::new("assets"))
        .fallback_service(ServeDir::new("crates/api/site"));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
