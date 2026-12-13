//! The rules of the example: money and orders.

pub mod money;
pub mod order;

pub use money::Money;

#[macro_export]
macro_rules! price {
    ($value:expr) => {
        $value
    };
}
