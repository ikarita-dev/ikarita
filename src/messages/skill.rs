//! The messages of `skill` (10d, "The messages of skill"), and the note
//! `skill-outdated` of `map` and `open`. Each path is absolute (10a).

use std::io;
use std::path::Path;

use ikarita_model::NAME;

use super::{Notice, system_message};
use crate::errors::ErrorMessage;

/// `no-home`: `HOME` is not set and no `--dir` is given.
#[must_use]
pub fn no_home() -> ErrorMessage {
    ErrorMessage::whole(
        "no-home",
        "HOME is not set. Give the folder with --dir <folder>.",
        Vec::new(),
    )
}

/// `skill-foreign`: a `SKILL.md` that the tool did not write.
#[must_use]
pub fn skill_foreign(path: &Path) -> ErrorMessage {
    ErrorMessage::whole(
        "skill-foreign",
        &format!(
            "did not write {}: a different SKILL.md is there. Move it, or install with --dir <folder>.",
            path.display()
        ),
        Vec::new(),
    )
}

/// `skill-not-file`: `SKILL.md` is a symbolic link or not a regular file.
#[must_use]
pub fn skill_not_file(path: &Path) -> ErrorMessage {
    ErrorMessage::whole(
        "skill-not-file",
        &format!(
            "did not write {}: it is not a regular file.",
            path.display()
        ),
        Vec::new(),
    )
}

/// `skill-write-failed`: the write fails; the message of the system has
/// no `(os error <n>)`, as in `write-failed`.
#[must_use]
pub fn skill_write_failed(path: &Path, error: &io::Error) -> ErrorMessage {
    ErrorMessage::whole(
        "skill-write-failed",
        &format!(
            "could not write {} ({}).",
            path.display(),
            system_message(error)
        ),
        Vec::new(),
    )
}

/// The note `skill-outdated`: an installed skill of a different version.
#[must_use]
pub fn skill_outdated(path: &Path, version: &str, tool: &str) -> Notice {
    Notice {
        code: "skill-outdated",
        message: format!(
            "the skill at {} is for {NAME} {version}, and this is {NAME} {tool}. Run \"{NAME} skill\" to update it.",
            path.display()
        ),
    }
}
