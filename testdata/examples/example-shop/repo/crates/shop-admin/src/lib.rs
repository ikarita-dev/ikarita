//! The desktop app for the staff of the shop.
//!
//! The window shows the orders and the stock, and lets the staff change
//! the price of a product.

use askama::Template;

/// The page with the list of the orders.
#[derive(Template)]
#[template(path = "pages/orders.html")]
pub struct OrdersPage {
    pub orders: Vec<OrderRow>,
}

/// The page with the stock of each product.
#[derive(Template)]
#[template(path = "pages/stock.html")]
pub struct StockPage {
    pub products: Vec<StockRow>,
}

/// One row of the list of the orders.
pub struct OrderRow {
    pub number: String,
    pub state: String,
}

/// One row of the stock.
pub struct StockRow {
    pub product: String,
    pub count: u32,
}
