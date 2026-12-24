//! The loans: a book goes out and comes back.

use axum::extract::{Form, State};
use axum::routing::{on, post, MethodFilter};
use axum::Router;
use ledger::{change, Change};

use crate::error::Reply;
use crate::session::Librarian;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/loans", post(lend))
        .route("/loans/{id}", on(MethodFilter::DELETE, give_back))
}

async fn lend(_: Librarian, State(state): State<AppState>, Form(ids): Form<(i64, i64)>) -> Reply<()> {
    let (member, book) = ids;
    change(&state.db, Change::Lend { member, book }).await?;
    Ok(())
}

async fn give_back(State(state): State<AppState>, Form(loan): Form<i64>) -> Reply<()> {
    change(&state.db, Change::GiveBack { loan }).await?;
    Ok(())
}
