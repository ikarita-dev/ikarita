//! The one definition of the name of the product (D30, D62, D148).

/// The name of the product, as a literal, so that a constant text can
/// include it with `concat!`.
#[macro_export]
macro_rules! product_name {
    () => {
        "ikarita"
    };
}

/// The name of the product.
pub const NAME: &str = product_name!();
