//! The words for a program of the computer that the tool needs and does not
//! find (10d): `git` and `go`. No program of the repository runs (D1082), so
//! a person who sees it in the `PATH` learns why the tool does not.

use ikarita_model::{FromFiles, NAME};

use super::Notice;
use crate::errors::ErrorMessage;

/// Why a program that is only in the repository does not run.
fn only_inside(command: &str) -> String {
    format!(
        "the command \"{command}\" is only in a folder of this repository: {NAME} runs no program from there"
    )
}

/// `git-missing`; `left_out` is true when `git` is only in the repository.
#[must_use]
pub(super) fn git_missing(left_out: bool) -> ErrorMessage {
    let (message, place) = if left_out {
        (only_inside("git"), " outside of this repository")
    } else {
        ("the command \"git\" was not found".to_owned(), "")
    };
    ErrorMessage::new(
        "git-missing",
        &message,
        &format!("Install git 2.31 or later{place}, then run the command again."),
        Vec::new(),
    )
}

/// The warning `read-from-files` (10d): the command of the language gave no
/// answer, so the reader read the files alone. `left_out` is true when the
/// command is only in a folder of the repository.
#[must_use]
pub fn read_from_files(all: &[FromFiles], left_out: bool) -> Option<Notice> {
    let first = all.first()?;
    let (command, manifest) = (first.command, &first.manifest);
    let reason = match &first.version {
        Some(version) if !first.missing => {
            format!("{manifest} needs {command} {version}, and the {command} here is older")
        }
        _ if !first.missing => format!("the {command} here is too old for {manifest}"),
        _ if left_out => format!(
            "{manifest} needs {command}, and {}",
            only_inside(command.as_str())
        ),
        _ => format!("the command \"{command}\" is needed for {manifest} and was not found"),
    };
    let others = match all.len() - 1 {
        0 => String::new(),
        others => format!(" (and for {others} more)"),
    };
    Some(Notice {
        code: "read-from-files",
        message: format!(
            "{reason}{others}. {NAME} read the packages from the files and downloaded nothing. The map has each package, but {command} did not check the list."
        ),
    })
}
