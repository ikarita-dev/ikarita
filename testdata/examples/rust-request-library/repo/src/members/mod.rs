//! The pages of the members.

use askama::Template;
use axum::extract::{Path, State};
use axum::response::Html;
use axum::routing::get;
use axum::Router;

use crate::clock;
use crate::error::Reply;
use crate::state::AppState;

mod store;

pub use store::{Member, MemberStore};

#[derive(Template)]
#[template(path = "members/list.html")]
struct MembersPage {
    members: Vec<Member>,
    hour: u32,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list))
        .route("/{id}/remind", axum::routing::post(remind))
}

async fn list(State(state): State<AppState>) -> Reply<Html<String>> {
    let members = state.members.all().await?;
    let hour = clock::hour();
    Ok(Html(MembersPage { members, hour }.render().unwrap()))
}

async fn remind(State(state): State<AppState>, Path(id): Path<i64>) -> Reply<()> {
    let member = state.members.find(id).await?;
    state.notifier.send(&member).await?;
    Ok(())
}
