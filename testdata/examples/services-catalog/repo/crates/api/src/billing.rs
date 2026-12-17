//! The bills of the orders.

use stripe::Client;

/// The client of the payment service.
pub fn client() -> Client {
    let key = std::env::var("STRIPE_SECRET_KEY").unwrap_or_default();
    Client::new(key)
}
