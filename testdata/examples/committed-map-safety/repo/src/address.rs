//! The address line of a label.

/// Gives the address line for the name.
pub fn line(name: &str) -> String {
    format!("To: {name}")
}
