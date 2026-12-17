//! The orders in the database.

use std::env;

/// The pool of the database.
pub async fn pool() -> sqlx::PgPool {
    let url = env::var("DATABASE_URL").unwrap_or_default();
    sqlx::PgPool::connect(&url).await.unwrap()
}
