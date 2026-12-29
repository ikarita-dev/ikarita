use axum::extract::State;
use sqlx::PgPool;

/// Each name here has no `CREATE TABLE`, and none is a missing table.
const NOT_MISSING: [&str; 7] = [
    "SELECT name FROM open_beds",
    "WITH recent AS (SELECT id FROM beds) SELECT id FROM recent",
    "SELECT day FROM beds, generate_series(1, 7) AS day",
    "SELECT count(*) FROM information_schema.tables",
    "SELECT count(*) FROM pg_stat_activity WHERE true",
    "SELECT version FROM _sqlx_migrations",
    "SELECT extract(year FROM planted_at) FROM beds",
];

pub async fn show(State(pool): State<PgPool>) -> String {
    let order = std::env::var("ORDER").unwrap_or_default();
    let seeds = format!("SELECT name FROM seeds {order}");
    sqlx::query(&seeds).fetch_all(&pool).await.unwrap();
    sqlx::query("SELECT name FROM open_beds").fetch_all(&pool).await.unwrap();
    sqlx::query("WITH recent AS (SELECT id FROM beds) SELECT id FROM recent").fetch_all(&pool).await.unwrap();
    sqlx::query("SELECT day FROM beds, generate_series(1, 7) AS day").fetch_all(&pool).await.unwrap();
    sqlx::query("SELECT count(*) FROM information_schema.tables").fetch_all(&pool).await.unwrap();
    sqlx::query("SELECT count(*) FROM pg_stat_activity WHERE true").fetch_all(&pool).await.unwrap();
    sqlx::query("SELECT version FROM _sqlx_migrations").fetch_all(&pool).await.unwrap();
    sqlx::query("SELECT extract(year FROM planted_at) FROM beds").fetch_all(&pool).await.unwrap();
    NOT_MISSING.len().to_string()
}
