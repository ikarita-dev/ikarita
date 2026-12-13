use serde::{Deserialize, Serialize};

/// An amount of money, in cents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Money {
    pub cents: i64,
}

impl Money {
    /// The sum of two amounts.
    pub fn plus(self, other: Money) -> Money {
        Money {
            cents: self.cents + other.cents,
        }
    }
}
