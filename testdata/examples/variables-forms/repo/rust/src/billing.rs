//! Uses the payment service.

/// The client.
pub fn client() -> stripe::Client {
    stripe::Client::new(std::env::var("STRIPE_SECRET_KEY").unwrap_or_default())
}
