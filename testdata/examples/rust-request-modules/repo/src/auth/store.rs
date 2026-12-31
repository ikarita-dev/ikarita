use sqlx::PgPool;

pub async fn sessions(pool: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM sessions").fetch_one(pool).await
}

pub async fn roles(pool: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM roles").fetch_one(pool).await
}
