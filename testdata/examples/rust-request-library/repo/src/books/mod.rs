//! The pages of the books.

use axum::routing::{get, post};
use axum::Router;

use crate::paths;
use crate::state::AppState;

mod pages;
mod search;

pub use search::search;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(paths::BOOKS, get(pages::list).post(pages::add))
        .route(paths::BOOK, get(pages::show))
        .route("/books/search", post(search))
}
