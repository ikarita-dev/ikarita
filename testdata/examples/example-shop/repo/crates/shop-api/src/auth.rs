//! Checks the token of a caller and says if the caller is a customer, a staff member or an agent.

use crate::error::ApiError;
use crate::state::AppState;

/// Who calls the API.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caller {
    Customer,
    Staff,
    Agent,
}

impl Caller {
    /// True for an agent.
    pub fn is_agent(self) -> bool {
        matches!(self, Caller::Agent)
    }
}

/// The caller of a token, or an error when the token is not known.
pub fn caller(state: &AppState, token: &str) -> Result<Caller, ApiError> {
    match state.token_kind(token) {
        Some("customer") => Ok(Caller::Customer),
        Some("staff") => Ok(Caller::Staff),
        Some("agent") => Ok(Caller::Agent),
        _ => Err(String::from("the token is not known").into()),
    }
}
