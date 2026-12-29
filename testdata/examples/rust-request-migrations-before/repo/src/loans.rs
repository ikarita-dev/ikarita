//! Writes down who has which seeds.

use axum::extract::State;
use sqlx::PgPool;

pub async fn take(State(pool): State<PgPool>) {
    let _ = sqlx::query("INSERT INTO loans (id, seed_id, person) VALUES ($1, $2, $3)")
        .execute(&pool)
        .await;
}

pub async fn bring_back(State(pool): State<PgPool>) {
    let _ = sqlx::query("DELETE FROM loans WHERE id = $1")
        .execute(&pool)
        .await;
}
