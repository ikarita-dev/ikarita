//! The page of the notices.

use askama::Template;
use axum::Router;
use axum::response::Html;
use axum::routing::{get, post};
use rusqlite::Connection;

const SCHEMA: &str = "CREATE TABLE notices (id INTEGER PRIMARY KEY, title TEXT)";

#[derive(Template)]
#[template(path = "board.html")]
struct Board {
    titles: Vec<String>,
}

impl Board {
    fn asset(&self, name: &str) -> &'static str {
        crate::assets::url(name)
    }
}

pub fn router() -> Router {
    Router::new()
        .route("/", get(board))
        .route("/notices/{id}/answers", post(answer))
}

async fn board() -> Html<String> {
    let store = Connection::open("board.db").expect("the store");
    store.execute(SCHEMA, []).ok();
    let mut query = store
        .prepare("SELECT title FROM notices")
        .expect("a good query");
    let rows = query.query_map([], |row| row.get(0)).expect("the rows");
    let titles = rows.flatten().collect();
    Html(Board { titles }.render().unwrap_or_default())
}

async fn answer() -> &'static str {
    crate::mail::tell("person@example.com");
    "sent"
}
