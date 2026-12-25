//! All the routes of the desk.

use askama::Template;
use axum::response::{Html, Redirect};
use axum::routing::get;
use axum::Router;
use tower_http::services::ServeDir;

use crate::state::AppState;
use crate::{admin, books, loans, members, paths};

#[derive(Template)]
#[template(path = "not_found.html")]
struct NotFound;

pub fn all(state: AppState) -> Router {
    let mut app = Router::new()
        .route("/", get(|| async { Redirect::to(paths::BOOKS) }))
        .merge(books::router())
        .nest("/members", members::router())
        .nest("/admin", admin::router());
    if state.lends {
        app = app.merge(loans::router());
    }
    app.nest_service("/static", ServeDir::new("static"))
        .fallback(not_found)
        .with_state(state)
}

async fn not_found() -> Html<String> {
    Html(NotFound.render().unwrap())
}
