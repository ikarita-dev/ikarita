//! The errors of the tasks. A finding of a check is not an error: an error
//! means that the task could not run.

use std::fmt;
use std::path::PathBuf;

#[derive(Debug)]
pub enum Error {
    /// A program could not start, or it failed.
    Program { program: String, detail: String },
    /// A file could not be read.
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    /// A file could not be written.
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
    /// A folder could not be removed.
    Remove {
        path: PathBuf,
        source: std::io::Error,
    },
    /// `xtask/line-exceptions.toml` is not in its form.
    Exceptions { line: usize, detail: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Program { program, detail } => write!(f, "{program}: {detail}"),
            Error::Read { path, source } => write!(f, "cannot read {}: {source}", path.display()),
            Error::Write { path, source } => {
                write!(f, "cannot write {}: {source}", path.display())
            }
            Error::Remove { path, source } => {
                write!(f, "cannot remove {}: {source}", path.display())
            }
            Error::Exceptions { line, detail } => {
                write!(f, "{}, line {line}: {detail}", crate::exceptions::PATH)
            }
        }
    }
}

impl std::error::Error for Error {}
