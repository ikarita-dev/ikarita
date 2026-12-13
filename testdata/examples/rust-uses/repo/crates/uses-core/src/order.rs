//! An order and its state.

pub struct Order;

pub enum State {
    Open,
    Closed,
}

pub trait Priced {}

impl Order {
    pub fn new() -> Order {
        Order
    }
}
