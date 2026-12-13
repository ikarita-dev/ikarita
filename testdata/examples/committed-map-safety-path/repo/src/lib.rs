//! The stamps of the shop parcels.

/// Gives the number of stamps for the weight in grams.
pub fn stamps(grams: u32) -> u32 {
    grams.div_ceil(100)
}
