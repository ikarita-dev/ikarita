use axum::extract::State;
use sqlx::PgPool;

/// A migration makes `beds`. Nothing makes `gardeners` and `visits`.
pub async fn list(State(pool): State<PgPool>) -> String {
    let rows = sqlx::query(
        "SELECT v.id FROM visits v
         JOIN beds b ON b.id = v.bed_id
         JOIN gardeners g ON g.id = v.gardener_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    rows.len().to_string()
}

pub async fn add(State(pool): State<PgPool>) {
    sqlx::query("INSERT INTO visits (bed_id) VALUES ($1)")
        .bind(1_i64)
        .execute(&pool)
        .await
        .unwrap();
}
