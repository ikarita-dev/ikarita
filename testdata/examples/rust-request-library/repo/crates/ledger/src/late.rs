//! The loans that are late.

use sqlx::PgPool;

pub struct LateLoan {
    pub member: String,
    pub days: i64,
}

pub async fn late(db: &PgPool) -> sqlx::Result<Vec<LateLoan>> {
    sqlx::query_as(include_str!("late.sql")).fetch_all(db).await
}
