//! What a product is: its name, its unit price and its picture.

/// One product of the shop.
#[derive(Clone, Debug, Default)]
pub struct Product {
    pub name: String,
    pub unit_cents: i64,
    pub picture: Option<String>,
}
