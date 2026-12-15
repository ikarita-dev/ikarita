//! The messages of freshness (10d, "The messages of map and check" for
//! the setup, "The messages of the hook"; 11a, 11b, 11c), with the name
//! of the tool from its one definition.

use ikarita_model::NAME;

use super::Notice;
use crate::errors::ErrorMessage;

/// The events of the hooks, in their order (11b).
pub const EVENTS: [&str; 4] = [
    "pre-commit",
    "pre-merge-commit",
    "post-commit",
    "post-merge",
];

/// The first 7 digits of a commit.
#[must_use]
pub fn short(commit: &str) -> &str {
    commit.get(..7).unwrap_or(commit)
}

/// The note `setup` of the installed hooks (`hooks-installed`, 11b).
#[must_use]
pub fn hooks_installed() -> Notice {
    let [first, second, third, last] = EVENTS;
    Notice {
        code: "setup",
        message: format!(
            "installed the git hooks {first}, {second}, {third} and {last}; they keep the map current at each commit and merge."
        ),
    }
}

/// The note `setup` of a kept hook (`hook-kept`, 11b).
#[must_use]
pub fn hook_kept(event: &str) -> Notice {
    Notice {
        code: "setup",
        message: format!(
            "kept the hook {event} that was there; it runs first, as before-{NAME}/{event}."
        ),
    }
}

/// The note `setup` of an older kept hook (`hook-kept-older`, 11b): the
/// event and the path where it is kept.
#[must_use]
pub fn hook_kept_older(event: &str, path: &str) -> Notice {
    Notice {
        code: "setup",
        message: format!("kept the older hook {event} as {path}; it does not run."),
    }
}

/// The note `setup` of the merge setting (`merge-driver-set`, 11b).
#[must_use]
pub fn merge_driver_set() -> Notice {
    Notice {
        code: "setup",
        message: format!("set the merge driver \"{NAME}\" in the git setting of this clone."),
    }
}

/// The note `setup` of the CI job file (`ci-job-written`, 11b).
#[must_use]
pub fn ci_job_written(path: &str) -> Notice {
    Notice {
        code: "setup",
        message: format!("wrote {path}; CI checks the map at each push and pull request."),
    }
}

/// The note `setup` of a CI job file that was not written
/// (`ci-job-not-written`, 11b).
#[must_use]
pub fn ci_job_not_written(path: &str) -> Notice {
    Notice {
        code: "setup",
        message: format!("did not write {path}: a different file has this name."),
    }
}

/// The note `setup` of a first map in CI (`hooks-skipped-ci`, 11b).
#[must_use]
pub fn hooks_skipped_ci() -> Notice {
    Notice {
        code: "setup",
        message: format!(
            "installed no git hook and no merge driver, because this runs in CI; run \"{NAME} map\" in a clone on a computer to install them."
        ),
    }
}

/// The warning `hooks-not-installed` (11b): the path and the message.
#[must_use]
pub fn hooks_not_installed(path: &str, message: &str) -> Notice {
    Notice {
        code: "hooks-not-installed",
        message: format!("the git hooks were not installed: {path}: {message}."),
    }
}

/// The line that a hook of the repository needs for the event (11b): it
/// runs the tool, and prints the line `hook-no-tool` when the tool is not
/// on the `PATH`.
#[must_use]
pub fn hook_line(event: &str) -> String {
    format!(
        "if command -v {NAME} >/dev/null 2>&1; then {NAME} hook {event} \"$@\" || true; else echo '{NAME}: {}' >&2; fi",
        hook_no_tool()
    )
}

/// The warning `hooks-missing` (11b, D121): the event and the file where
/// the line goes.
#[must_use]
pub fn hooks_missing(event: &str, file: &str) -> Notice {
    Notice {
        code: "hooks-missing",
        message: format!(
            "the git hook {event} does not run {NAME}, so the map does not stay current. Add this line to {file}: {}",
            hook_line(event)
        ),
    }
}

/// The note `conflicts-resolved` (11d).
#[must_use]
pub fn conflicts_resolved() -> Notice {
    Notice {
        code: "conflicts-resolved",
        message: format!("the conflicts in docs/{NAME}/ are resolved with the new map."),
    }
}

/// The note `version-raised` (11c): the version of the tool and the
/// version that the map had.
#[must_use]
pub fn version_raised(tool: &str, map: &str) -> Notice {
    Notice {
        code: "version-raised",
        message: format!(
            "the map now has the version {tool} (it had {map}). The CI job file installs {tool}."
        ),
    }
}

/// The warning `hook-failed` (11a): the hook could not make or write the
/// map, for the error that `map` gives in that case.
#[must_use]
pub fn hook_failed(error: &ErrorMessage) -> Notice {
    Notice {
        code: "hook-failed",
        message: format!(
            "the map was not updated: {}. Run \"{NAME} map\" for the details, then commit.",
            error.reason
        ),
    }
}

/// The line of the hook script when it finds no tool (`hook-no-tool`,
/// 11b), without `<name>: `.
#[must_use]
pub fn hook_no_tool() -> String {
    format!(
        "the map was not updated: the command \"{NAME}\" was not found. Install it, then run \"{NAME} map\" and commit."
    )
}

/// The note `commit-replaced` (D120).
#[must_use]
pub fn commit_replaced(old: &str, new: &str) -> Notice {
    Notice {
        code: "commit-replaced",
        message: format!(
            "the map was added to the commit {}; it is now {}.",
            short(old),
            short(new)
        ),
    }
}

/// The warning `commit-not-replaced` (D120): the commit and the reason.
#[must_use]
pub fn commit_not_replaced(commit: &str, reason: &str) -> Notice {
    Notice {
        code: "commit-not-replaced",
        message: format!(
            "the commit {} has an old map: {reason}. Run \"{NAME} map\" and commit.",
            short(commit)
        ),
    }
}
