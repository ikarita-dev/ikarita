//! How a price is calculated: the price of each line of an order, with the discount for a large quantity.

use crate::order::Order;

/// The price of one line of an order, in cents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Price {
    pub cents: i64,
}

/// The quantity from which a line gets the discount.
const LARGE: u32 = 10;

/// The price of a line: the unit price times the quantity, with 5 percent
/// less for a large quantity.
pub fn line_price(unit: i64, quantity: u32) -> Price {
    let full = unit * i64::from(quantity);
    let cents = if quantity >= LARGE { full * 90 / 100 } else { full };
    Price { cents }
}

/// The total of an order.
pub fn total(order: &Order) -> i64 {
    order.lines.iter().map(|(_, _, price)| price.cents).sum()
}

#[cfg(test)]
mod tests;
