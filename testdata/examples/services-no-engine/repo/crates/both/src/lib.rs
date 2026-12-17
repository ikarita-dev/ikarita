//! A crate with sqlx and two database features.

/// The pool of the cache.
pub type Cache = sqlx::SqlitePool;
/// The pool of the orders.
pub type Orders = sqlx::PgPool;
