//! The pages of the shop, made from templates.

mod mail;

use askama::Template;

/// One order in a list.
pub struct Order {
    pub number: String,
}

/// The list of the orders.
#[derive(Template)]
#[template(path = "orders/list.html")]
pub struct OrderList {
    pub orders: Vec<Order>,
}

/// A small page with its template in the code: it has no path, so it is
/// not a page of the map.
#[derive(Template)]
#[template(source = "<p>{{ text }}</p>", ext = "html")]
pub struct Notice {
    pub text: String,
}
