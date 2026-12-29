//! Writes down who has which seeds.

use axum::extract::State;
use sqlx::PgPool;

pub async fn take(State(pool): State<PgPool>) {
    let _ = sqlx::query("INSERT INTO loans (id, seed_id, person) VALUES ($1, $2, $3)")
        .execute(&pool)
        .await;
    let _ = sqlx::query("INSERT INTO letters (id, loan_id) VALUES ($1, $2)")
        .execute(&pool)
        .await;
}

pub async fn bring_back(State(pool): State<PgPool>) {
    let _ = sqlx::query("DELETE FROM loans WHERE id = $1 AND person = $2")
        .execute(&pool)
        .await;
}
