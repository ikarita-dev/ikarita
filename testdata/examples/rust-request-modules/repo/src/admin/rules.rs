use sqlx::PgPool;

use crate::auth::store;

pub async fn allow(pool: &PgPool) -> Result<bool, sqlx::Error> {
    Ok(store::roles(pool).await? > 0)
}
