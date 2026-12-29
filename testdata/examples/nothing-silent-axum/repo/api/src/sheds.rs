use axum::extract::State;
use sqlx::PgPool;

/// The code makes this table from a list, which the map does not read.
static STEPS: &[&str] = &[
    "
CREATE TABLE sheds (
    id BIGSERIAL PRIMARY KEY
)",
    "ALTER TABLE sheds ADD COLUMN name TEXT",
];

pub async fn prepare(pool: &PgPool) {
    for step in STEPS {
        sqlx::query(step).execute(pool).await.unwrap();
    }
}

pub async fn list(State(pool): State<PgPool>) -> String {
    let rows = sqlx::query("SELECT name FROM sheds").fetch_all(&pool).await.unwrap();
    rows.len().to_string()
}
