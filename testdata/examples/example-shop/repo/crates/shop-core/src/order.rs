//! What an order is: the lines of products that a customer buys, and the state of the order.

use crate::pricing::Price;

/// One order of a customer.
#[derive(Clone, Debug, Default)]
pub struct Order {
    pub number: String,
    pub email: String,
    pub lines: Vec<(String, u32, Price)>,
    pub state: State,
}

/// Where an order is in its life.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Placed,
    Paid,
    Sent,
    Refunded,
}

impl Order {
    /// The text of one line for each product.
    pub fn summary(&self) -> String {
        self.lines
            .iter()
            .map(|(product, count, _)| format!("{count} x {product}"))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The number of the order.
    pub fn number(&self) -> String {
        self.number.clone()
    }

    /// The email address of the customer.
    pub fn email(&self) -> &str {
        &self.email
    }
}
