//! The beds and what grows in them.

use crate::seeds::Seed;
use crate::water::Plan;

pub struct Bed {
    pub seed: Seed,
    pub plan: Plan,
}
