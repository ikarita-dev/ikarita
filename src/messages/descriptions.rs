//! The messages of the rule of the descriptions (10d, D341 to D343) and
//! of the block of `AGENTS.md` (D340).

use ikarita_model::NAME;

use super::Notice;
use crate::errors::ErrorMessage;

/// The name of the variable of the base of `check`: `<NAME>_BASE`.
#[must_use]
pub fn base_variable() -> String {
    format!("{}_BASE", NAME.to_ascii_uppercase())
}

/// The name of the variable of the mode of `check`:
/// `<NAME>_DESCRIPTIONS`.
#[must_use]
pub fn mode_variable() -> String {
    format!("{}_DESCRIPTIONS", NAME.to_ascii_uppercase())
}

/// `usage`: a mode of the descriptions that is not `fail` or `warn`.
#[must_use]
pub fn bad_mode(source: &str, value: &str) -> ErrorMessage {
    ErrorMessage::new(
        "usage",
        &format!("{source} must be fail or warn, not '{value}'"),
        &format!("Run \"{NAME} check --help\"."),
        Vec::new(),
    )
}

/// `descriptions-not-checked`: `check` could not find what changed.
#[must_use]
pub fn descriptions_not_checked(reason: &str) -> Notice {
    Notice {
        code: "descriptions-not-checked",
        message: format!(
            "the descriptions of the changed parts were not checked: {reason}. The check of the map is not changed."
        ),
    }
}

/// The reason when no base is given in CI.
#[must_use]
pub fn no_base_given() -> String {
    format!(
        "no base commit was given (--base or {}). The CI job file of {NAME} gives it",
        base_variable()
    )
}

/// The reason of the zero commit: a push that made a new branch.
#[must_use]
pub fn base_is_zero() -> String {
    "the push made a new branch, so no commit comes before it. A pull request checks them"
        .to_owned()
}

/// The reason of a base that is not in the clone.
#[must_use]
pub fn base_not_found(base: &str) -> String {
    format!(
        "the commit '{base}' is not in this clone (a first commit, or a clone with too little history: use fetch-depth: 0)"
    )
}

/// `agents-block`: the tool wrote its block in the file.
#[must_use]
pub fn agents_block_written(path: &str) -> Notice {
    Notice {
        code: "agents-block",
        message: format!(
            "wrote the block of {NAME} in {path}: the rules for agents. Commit it with the code."
        ),
    }
}

/// `agents-block`: the hook put the block into the commit.
#[must_use]
pub fn agents_block_committed(path: &str) -> Notice {
    Notice {
        code: "agents-block",
        message: format!(
            "wrote the block of {NAME} in {path}: the rules for agents. It is in this commit."
        ),
    }
}

/// `agents-block-unstaged`: the hook wrote the block, but the file has
/// other changes, so the hook did not put it into the commit.
#[must_use]
pub fn agents_block_unstaged(path: &str) -> Notice {
    Notice {
        code: "agents-block-unstaged",
        message: format!(
            "wrote the block of {NAME} in {path}, but {path} has other changes that are not staged, so it is not in this commit. Commit {path}."
        ),
    }
}

/// `agents-block-broken`: the file has the markers of the block in a
/// form that the tool does not change.
#[must_use]
pub fn agents_block_broken(path: &str) -> Notice {
    Notice {
        code: "agents-block-broken",
        message: format!(
            "did not change {path}: its lines <!-- {NAME}:start … --> and <!-- {NAME}:end --> are not one pair. Keep one pair, or remove both."
        ),
    }
}

/// `agents-block-not-file`: the file is a symbolic link or not a regular
/// file.
#[must_use]
pub fn agents_block_not_file(path: &str) -> Notice {
    Notice {
        code: "agents-block-not-file",
        message: format!("did not write the block of {NAME} in {path}: it is not a regular file."),
    }
}
