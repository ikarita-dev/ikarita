use sqlx::PgPool;

pub async fn make(pool: &PgPool) -> Result<String, sqlx::Error> {
    let code = passcode::make();
    sqlx::query("INSERT INTO codes (code) VALUES ($1)").bind(&code).execute(pool).await?;
    Ok(code)
}
