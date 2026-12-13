//! The rules of the shop: what an order is, how a price is calculated, and
//! when a product is in stock. It has no knowledge of HTTP or of the database.

mod money;
mod order;
mod pricing;
mod product;
mod stock;

pub use money::Money;
pub use order::Order;
pub use pricing::Price;
pub use product::Product;
pub use stock::Stock;
