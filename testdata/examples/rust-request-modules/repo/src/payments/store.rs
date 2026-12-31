use sqlx::PgPool;

use crate::auth::store;

pub async fn all(pool: &PgPool) -> Result<i64, sqlx::Error> {
    store::sessions(pool).await?;
    sqlx::query_scalar("SELECT count(*) FROM payments").fetch_one(pool).await
}

pub async fn remove(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let done = sqlx::query("DELETE FROM payments WHERE old").execute(pool).await?;
    Ok(done.rows_affected())
}
