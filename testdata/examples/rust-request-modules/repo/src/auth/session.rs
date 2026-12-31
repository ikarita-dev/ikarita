use sqlx::PgPool;

use super::store;

pub async fn check(pool: &PgPool) -> Result<i64, sqlx::Error> {
    store::sessions(pool).await
}
