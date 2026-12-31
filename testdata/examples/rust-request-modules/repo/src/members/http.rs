use axum::extract::State;
use axum::routing::get;
use axum::Router;
use sqlx::PgPool;

use super::{rules, store};
use crate::auth::session;
use crate::errors::tools::AppError;

pub fn routes() -> Router<PgPool> {
    Router::new().route("/api/members", get(list).delete(change))
}

async fn list(State(pool): State<PgPool>) -> Result<String, AppError> {
    session::check(&pool).await?;
    let _ = crate::mail::tools::send("a member");
    Ok(store::all(&pool).await?.to_string())
}

async fn change(State(pool): State<PgPool>) -> Result<String, AppError> {
    session::check(&pool).await?;
    rules::allow(&pool).await?;
    Ok(store::remove(&pool).await?.to_string())
}
