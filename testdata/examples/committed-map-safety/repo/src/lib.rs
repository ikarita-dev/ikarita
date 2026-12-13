//! The labels of the shop parcels: the address and the weight.

mod address;

/// Gives the text of one label.
pub fn label(name: &str) -> String {
    address::line(name)
}
