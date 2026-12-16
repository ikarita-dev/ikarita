//! The answers to a local page (14b, "A share from a local page"; D193):
//! the page that `open` writes is a file, so its browser sends
//! `Origin: null`. Only the two write routes of the API answer it with
//! `Access-Control-Allow-Origin: null`, and only when the variable
//! `LOCAL_PAGES` is `on`. A read of a share never gets it.
//!
//! `Origin: null` is not a guard: a page of any site sends it from a
//! sandboxed frame. The guards stay the size limit, the limits of
//! requests and the expiry (14f, "A share from a page").

use ikarita_share::api::header;

use crate::answer::Answer;
use crate::platform::Incoming;

/// The origin that a browser sends from a page of a file.
const LOCAL_ORIGIN: &str = "null";

/// How long a browser keeps the answer to a preflight, in seconds.
const MAX_AGE: &str = "600";

/// True when the request comes from a local page and the service answers
/// local pages.
pub fn from_local_page(request: &impl Incoming, on: bool) -> bool {
    on && request.header("Origin").as_deref() == Some(LOCAL_ORIGIN)
}

/// The answer `204` to the preflight of `POST` (a new share) or of
/// `DELETE` (a delete with the token). It is not counted in a limit.
pub fn preflight(method: &str) -> Answer {
    let headers = if method == "POST" {
        format!(
            "Content-Type, {}, {}, {}",
            header("Version"),
            header("Days"),
            header("Delete-Hash")
        )
    } else {
        header("Delete-Token")
    };
    allowed(Answer::empty(204), true)
        .with("Access-Control-Allow-Methods", method)
        .with("Access-Control-Allow-Headers", &headers)
        .with("Access-Control-Max-Age", MAX_AGE)
}

/// The answer of a write route, with `Access-Control-Allow-Origin: null`
/// for a local page, so that its script can read the answer.
pub fn allowed(answer: Answer, local: bool) -> Answer {
    if !local {
        return answer;
    }
    answer
        .with("Access-Control-Allow-Origin", LOCAL_ORIGIN)
        .with("Vary", "Origin")
}
