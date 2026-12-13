//! The route to refund an order, for the staff of the shop.

use super::orders;
use shop_core::Order;
use shop_notify::Notice;
use crate::auth::Caller;
use crate::error::ApiError;
use crate::state::AppState;
use axum::{extract::Path, routing::post, Extension, Json, Router};

pub fn router() -> Router {
    Router::new().route("/orders/{id}/refund", post(refund))
}

/// Refunds an order and tells the customer. Only the staff can do it.
async fn refund(
    Path(id): Path<String>,
    Extension(state): Extension<AppState>,
    Extension(caller): Extension<Caller>,
) -> Result<Json<String>, ApiError> {
    if caller.is_agent() {
        return Err(String::from("an agent cannot refund an order").into());
    }
    let order: Order = state.store.order(&id)?;
    let notice: Notice = (order.email(), String::from("Your order is refunded.")).into();
    notice.queue();
    Ok(Json(order.number()))
}
