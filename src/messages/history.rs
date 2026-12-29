//! The messages of the change view (10d; 13a): `since-not-commit`,
//! `look-not-recorded` and `compared-map-failed`.

use super::{Notice, short, whole};
use crate::errors::ErrorMessage;
use ikarita_model::NAME;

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

/// `nothing-to-compare`: `comment` with no commit before `HEAD` (37a).
#[must_use]
pub fn nothing_to_compare() -> ErrorMessage {
    whole(
        "nothing-to-compare",
        "there is no commit before HEAD to compare with. In a shallow clone, get one more commit (git fetch --deepen 1); else give --since <revision>.".to_owned(),
    )
}

/// The note `no-comment`: the change touches no part of the app.
#[must_use]
pub fn no_comment() -> Notice {
    Notice {
        code: "no-comment",
        message: "no part of the app changed, so there is no comment.".to_owned(),
    }
}

/// `comment-job-exists`: `comment --on`, and another file has the path (37b).
#[must_use]
pub fn comment_job_exists(path: &str) -> ErrorMessage {
    whole(
        "comment-job-exists",
        format!(
            "{path} exists with another text, and {NAME} does not write over it. To get the text of this version, delete the file and run \"{NAME} comment --on\" again."
        ),
    )
}

/// `comment-job-not-release`: `comment --on` of a build from source (37b).
#[must_use]
pub fn comment_job_not_release(path: &str) -> ErrorMessage {
    whole(
        "comment-job-not-release",
        format!(
            "did not write {path}: this build of {NAME} is not a release, and the job installs its version from crates.io. Run the command with a release."
        ),
    )
}

/// The warning `no-link`: `comment --link` made no shared map, so the text
/// has the command that opens the map (D1124).
#[must_use]
pub fn no_link(reason: &str) -> Notice {
    Notice {
        code: "no-link",
        message: format!(
            "the comment has no link to the map, it has the command that opens it: {reason}."
        ),
    }
}
