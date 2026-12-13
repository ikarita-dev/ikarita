//! The routes of the staff of the shop.

use crate::AppState;
use axum::{
    routing::{delete, get},
    Router,
};

/// The path of the check of the health of the API.
const HEALTH: &str = "/health";

/// The routes of the staff. The caller adds them under a prefix.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/users", get(users).delete(remove_user))
        .route("/users/:id", delete(remove_user).layer(audit()).patch(rename_user))
        .route(HEALTH, get(health))
}

async fn users() -> &'static str {
    "[]"
}

async fn remove_user() {}

async fn rename_user() {}

async fn health() -> &'static str {
    "ok"
}

fn audit() -> tower::layer::util::Identity {
    tower::layer::util::Identity::new()
}
