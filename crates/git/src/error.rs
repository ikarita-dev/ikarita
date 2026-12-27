//! Why a call of git gave no result.

use std::fmt;
use std::path::PathBuf;

use ikarita_exec::Finished;

/// Why a git call gave no result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GitError {
    /// No `git` on the `PATH`.
    Missing,
    /// The `git` of the `PATH` is only in a folder of the repository.
    LeftOut,
    /// The call failed, or did not stop in its time limit. `command` is
    /// `git <sub-command>`; `message` is the first line of its standard
    /// error (or the reason), and `details` the other lines.
    Failed {
        command: String,
        message: String,
        details: Vec<String>,
    },
    /// The call failed in a partial clone: perhaps an object is only at the
    /// remote, and the tool uses no network. As `Failed`.
    Partial {
        command: String,
        message: String,
        details: Vec<String>,
    },
    /// A temporary file or folder of the tool cannot be written: the
    /// path, and the message of the system.
    Write { path: PathBuf, message: String },
}

impl fmt::Display for GitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GitError::Missing => formatter.write_str("the command \"git\" was not found"),
            GitError::LeftOut => {
                formatter.write_str("the command \"git\" is only in a folder of the repository")
            }
            GitError::Failed {
                command, message, ..
            }
            | GitError::Partial {
                command, message, ..
            } => write!(formatter, "\"{command}\" failed: {message}"),
            GitError::Write { path, message } => {
                write!(
                    formatter,
                    "{} cannot be written ({message})",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for GitError {}

/// The run when it exited with 0, else its error.
pub(crate) fn succeeded(finished: Finished, command: &str) -> Result<Finished, GitError> {
    if finished.success() {
        Ok(finished)
    } else {
        Err(failed(command, &finished.stderr))
    }
}

/// The error of a call that exited with a code that is not 0: the first
/// line of its standard error, and the other lines as details.
pub(crate) fn failed(command: &str, stderr: &[u8]) -> GitError {
    let text = String::from_utf8_lossy(stderr);
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let message = lines
        .next()
        .map_or_else(|| "it gave no message".to_owned(), str::to_owned);
    GitError::Failed {
        command: command.to_owned(),
        message,
        details: lines.map(str::to_owned).collect(),
    }
}
