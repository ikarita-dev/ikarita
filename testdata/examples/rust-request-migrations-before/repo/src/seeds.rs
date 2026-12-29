//! Shows the seeds.

use axum::extract::State;
use sqlx::PgPool;

pub async fn list(State(pool): State<PgPool>) -> String {
    let seeds = sqlx::query("SELECT name FROM seeds ORDER BY name")
        .fetch_all(&pool)
        .await;
    seeds.map(|own| own.len().to_string()).unwrap_or_default()
}
