//! `Depends(get_db)` of FastAPI: code that runs before the one of a route.

use super::outline::{Call, Ex};

/// The call of `Depends` or of `Security`.
pub(super) fn call(ex: &Ex) -> Option<&Call> {
    match ex {
        Ex::Call(call) if matches!(call.callee.last(), "Depends" | "Security") => Some(call),
        _ => None,
    }
}

/// What a `Depends(…)` runs: the argument; `Some(None)` for `Depends()`,
/// which takes the type of the parameter. `None` for another expression.
pub(super) fn given(ex: &Ex) -> Option<Option<&Ex>> {
    call(ex).map(|call| call.at(0, "dependency"))
}

/// Each `Depends(…)` in an expression.
pub(super) fn all(ex: &Ex) -> Vec<&Call> {
    let mut found = Vec::new();
    let mut front = vec![ex];
    while let Some(ex) = front.pop() {
        found.extend(call(ex));
        front.extend(ex.inner());
    }
    found
}
