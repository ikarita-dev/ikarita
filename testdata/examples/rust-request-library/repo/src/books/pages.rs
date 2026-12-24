//! The list of the books, one book and a new book.

use askama::Template;
use axum::extract::{Form, Path, State};
use axum::response::{Html, Redirect};

use crate::clock;
use crate::error::Reply;
use crate::session::Librarian;
use crate::shelf::Book;
use crate::state::AppState;

#[derive(Template)]
#[template(path = "books/list.html")]
struct ListPage {
    books: Vec<Book>,
    today: String,
}

#[derive(Template)]
#[template(path = "books/show.html")]
struct ShowPage {
    book: Book,
    late: bool,
}

pub async fn list(State(state): State<AppState>) -> Reply<Html<String>> {
    let page = ListPage {
        books: state.shelf.all().await?,
        today: clock::today(),
    };
    Ok(Html(page.render().unwrap()))
}

pub async fn show(State(state): State<AppState>, Path(id): Path<i64>) -> Reply<Html<String>> {
    let (book, loans) = state.shelf.with_loans(id).await?;
    let mut late = false;
    for loan in &loans {
        late |= loan.is_late(&state.db).await;
    }
    Ok(Html(ShowPage { book, late }.render().unwrap()))
}

pub async fn add(
    _librarian: Librarian,
    State(AppState { shelf, .. }): State<AppState>,
    Form(title): Form<String>,
) -> Reply<Redirect> {
    shelf.add(&title).await?;
    Ok(Redirect::to("/books"))
}
