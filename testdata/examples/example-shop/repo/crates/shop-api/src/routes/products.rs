//! The routes of the product list, with the pictures of the bucket.

use shop_core::Order;
use axum::extract::Query;
use axum::routing::get;
use axum::{Extension, Json, Router};
use serde::Deserialize;
use worker::Env;

/// The filter of the product list.
#[derive(Deserialize)]
pub struct Filter {
    pub name: Option<String>,
}

/// The routes of the product list.
pub fn router() -> Router {
    Router::new().route("/products", get(list))
}

/// The products, each with the address of its picture in the bucket.
async fn list(Query(filter): Query<Filter>, Extension(env): Extension<Env>) -> Json<Vec<String>> {
    let mut lines: Vec<String> = Vec::new();
    // The bucket holds one picture for each product.
    let pictures = env.bucket("FILES").ok();
    for line in sample_lines() {
        let order: &Order = &line;
        if filter.name.as_deref().is_none_or(|name| order.summary().contains(name)) {
            let picture = pictures.as_ref().map_or("", |_| "/files/");
            lines.push(format!("{picture}{}", order.summary()));
        }
    }
    Json(lines)
}

/// One order line for each product, to show its price.
fn sample_lines() -> Vec<Order> {
    Vec::new()
}
