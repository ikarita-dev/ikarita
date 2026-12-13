//! An amount of money.

pub mod rates;

pub struct Money(pub u64);

pub fn convert(money: Money) -> Money {
    money
}
