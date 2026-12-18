//! The agent card of the shop.

const BASE: &str = "https://shop.example.com/a2a";

/// The agent card.
pub fn card() -> serde_json::Value {
    serde_json::json!({ "url": BASE, "home": "https://example.com" })
}
