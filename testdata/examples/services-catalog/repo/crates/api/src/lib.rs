//! The API of the shop.

pub mod billing;
pub mod db;

/// The secret of the webhook of the payment service.
pub fn webhook_secret() -> Option<String> {
    std::env::var("STRIPE_WEBHOOK_SECRET").ok()
}

pub use shared::Order;
