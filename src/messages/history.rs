//! The messages of the change view (10d; 13a): `since-not-commit`,
//! `look-not-recorded` and `compared-map-failed`.

use super::{Notice, short, whole};
use crate::errors::ErrorMessage;

/// `since-not-commit`: `--since` is not a commit (13a). `revision` is the
/// text that the developer gave.
#[must_use]
pub fn since_not_commit(revision: &str) -> ErrorMessage {
    whole(
        "since-not-commit",
        format!("--since \"{revision}\" is not a commit of this repository."),
    )
}

/// The warning `look-not-recorded` (13a, "How a look is written").
#[must_use]
pub fn look_not_recorded(reason: &str) -> Notice {
    Notice {
        code: "look-not-recorded",
        message: format!(
            "could not record this look ({reason}). The next open compares as if this look did not happen."
        ),
    }
}

/// The warning `compared-map-failed` (13a, "When the old tree cannot be
/// read"): the commit, and the message of the error without the prefix.
#[must_use]
pub fn compared_map_failed(commit: &str, message: &str) -> Notice {
    Notice {
        code: "compared-map-failed",
        message: format!(
            "no change to show: the map of {} could not be made. {message}",
            short(commit)
        ),
    }
}
