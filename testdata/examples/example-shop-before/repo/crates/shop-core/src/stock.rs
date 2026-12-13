//! When a product is in stock: the count of each product, and the rule for an order.

/// The count of each product in the store room.
#[derive(Clone, Debug, Default)]
pub struct Stock {
    pub counts: Vec<(String, u32)>,
}

impl Stock {
    /// True when the store room has the quantity of the product.
    pub fn has(&self, product: &str, quantity: u32) -> bool {
        self.counts
            .iter()
            .any(|(name, count)| name == product && *count >= quantity)
    }
}
