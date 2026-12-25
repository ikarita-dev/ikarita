//! The search in the titles. The function has the name of its module.

use axum::extract::{Form, State};
use axum::Json;

use crate::state::AppState;

pub async fn search(State(state): State<AppState>, Form(words): Form<String>) -> Json<Vec<String>> {
    let books = state.shelf.all().await.unwrap_or_default();
    Json(
        books
            .into_iter()
            .map(|book| book.title)
            .filter(|title| title.contains(&words))
            .collect(),
    )
}
