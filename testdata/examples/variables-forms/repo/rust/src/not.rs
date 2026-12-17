//! The forms that do not count.

const TOKEN_ENV: &str = "STRIPE_RUST_NOT_FIXED";

/// A name that is not a fixed text.
pub fn token() -> Option<String> {
    std::env::var(TOKEN_ENV).ok()
}
