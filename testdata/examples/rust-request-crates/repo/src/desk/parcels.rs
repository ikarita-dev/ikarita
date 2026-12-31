use axum::extract::State;
use sqlx::PgPool;

use crate::error::Error;
use crate::post;

pub async fn list(State(pool): State<PgPool>) -> Result<String, Error> {
    let known = boxes::count() + drivers::count() + labels::count() + maps::count();
    let all: i64 = sqlx::query_scalar("SELECT count(*) FROM parcels").fetch_one(&pool).await?;
    Ok((all + known).to_string())
}

pub async fn add(State(pool): State<PgPool>) -> Result<(), Error> {
    sqlx::query("INSERT INTO parcels (weight) VALUES ($1)").bind(scales::count()).execute(&pool).await?;
    post::tell().await
}
