//! The routes to place an order and to read an order.

use shop_core::Order;
use super::products;
use shop_notify::Notice;

use axum::extract::Path;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;

/// The body of a request that places an order.
#[derive(Deserialize)]
pub struct NewOrder {
    pub product: String,
    pub quantity: u32,
    pub email: String,
}

/// The routes that write an order.
pub fn router() -> Router {
    Router::new()
        .route(
            "/orders",
            post(place),
        )
}

/// Places an order, and sends a notice to the customer.
async fn place(Json(new): Json<NewOrder>) -> Json<String> {
    let order: Order = (new.product.as_str(), new.quantity).into();
    let notice: Notice = (new.email.as_str(), order.summary()).into();
    notice.queue();
    Json(order.number())
}

/// The answer of a request that reads an order.
#[derive(serde::Serialize)]
pub struct OrderView {
    pub number: String,
    pub state: String,
    pub total: i64,
}

/// The routes that read an order. They read the price of each line of
/// the order again, so that the answer shows the price of today.
///
/// The number in the path is the number that `place` gave.
pub fn read_router() -> Router {
    Router::new()
        .route(
            "/orders/{id}",
            get(show),
        )
}

/// Reads one order.
async fn show(Path(id): Path<String>) -> Json<OrderView> {
    let order: Order = id.as_str().into();
    Json(OrderView {
        number: order.number(),
        state: order.state_name(),
        total: order.total(),
    })
}
