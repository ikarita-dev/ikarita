use axum::extract::State;
use axum::routing::{get, post};
use axum::Router;
use sqlx::PgPool;

use super::{codes, session};
use crate::errors::tools::AppError;
use crate::mail::tools::send;

pub fn routes(with_demo: bool) -> Router<PgPool> {
    let router = Router::new().route("/api/session", get(show));
    if with_demo {
        router.route("/api/codes", post(demo))
    } else {
        router.route("/api/codes", post(ask))
    }
}

async fn show(State(pool): State<PgPool>) -> Result<String, AppError> {
    Ok(session::check(&pool).await?.to_string())
}

async fn demo() -> &'static str {
    "000000"
}

async fn ask(State(pool): State<PgPool>) -> Result<String, AppError> {
    let code = codes::make(&pool).await?;
    send(&code);
    Ok(code)
}
