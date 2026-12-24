//! Who works at the desk.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::error::Error;
use crate::state::AppState;

/// A person who can change the books.
pub struct Librarian {
    pub id: i64,
}

impl FromRequestParts<AppState> for Librarian {
    type Rejection = Error;

    async fn from_request_parts(_: &mut Parts, state: &AppState) -> Result<Self, Error> {
        let member = state.members.find(1).await?;
        Ok(Librarian { id: member.id })
    }
}
