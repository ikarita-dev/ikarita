//! The installation of the skill in one target (15, "The steps for each
//! target"). The tool never overwrites a `SKILL.md` that it did not
//! write, never writes through a symbolic link at `SKILL.md`, and never
//! changes or deletes another file of the folder.

use std::fs::DirBuilder;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;

use super::mark::{Found, mark, read_skill};
use crate::write::Temporary;

/// The result of one target.
#[derive(Debug)]
pub enum Outcome {
    /// There was no `SKILL.md`; the tool wrote it.
    Installed,
    /// A file of the tool of the version `before`; the tool wrote the text.
    Updated { before: String },
    /// A file of the tool with the bytes of the text.
    Unchanged { before: String },
    /// A `SKILL.md` that the tool did not write.
    Foreign,
    /// `SKILL.md` is a symbolic link, or not a regular file.
    NotFile,
    /// A folder, the read or the write failed; `before` is the version of
    /// the mark when the tool read it.
    Failed {
        before: Option<String>,
        error: io::Error,
    },
}

impl Outcome {
    /// The word of `result` in JSON (15).
    #[must_use]
    pub fn word(&self) -> &'static str {
        match self {
            Outcome::Installed => "installed",
            Outcome::Updated { .. } => "updated",
            Outcome::Unchanged { .. } => "unchanged",
            Outcome::Foreign | Outcome::NotFile => "refused",
            Outcome::Failed { .. } => "failed",
        }
    }

    /// The version of the mark of the file before the command.
    #[must_use]
    pub fn before(&self) -> Option<&str> {
        match self {
            Outcome::Updated { before } | Outcome::Unchanged { before } => Some(before),
            Outcome::Failed { before, .. } => before.as_deref(),
            _ => None,
        }
    }
}

/// The mode of the file of the skill (15).
const FILE_MODE: u32 = 0o644;

/// The mode of a new folder, less the umask (15).
const FOLDER_MODE: u32 = 0o755;

/// How many times the steps run when another program changes `SKILL.md`
/// during them.
const ATTEMPTS: usize = 3;

/// One run of the steps: a result, or the file changed during the steps
/// (with the version of the mark that the tool read, if any).
enum Step {
    Done(Outcome),
    Again(Option<String>),
}

/// Installs the text at the path of `SKILL.md`.
#[must_use]
pub fn install(path: &Path, text: &str) -> Outcome {
    install_between(path, text, &mut || {})
}

/// Installs the text; `between` runs after the temporary file is written
/// and before it takes the path (a test puts a file there).
pub(crate) fn install_between(path: &Path, text: &str, between: &mut dyn FnMut()) -> Outcome {
    let folder = path.parent().unwrap_or(Path::new("."));
    // A folder of the path can be a symbolic link to a folder; the tool
    // follows it.
    let made = DirBuilder::new()
        .recursive(true)
        .mode(FOLDER_MODE)
        .create(folder);
    if let Err(error) = made {
        return Outcome::Failed {
            before: None,
            error,
        };
    }
    let mut before = None;
    for _ in 0..ATTEMPTS {
        match attempt(path, folder, text, between) {
            Step::Done(outcome) => return outcome,
            Step::Again(read) => before = read.or(before),
        }
    }
    Outcome::Failed {
        before,
        error: io::Error::other("another program changes the file at the same time"),
    }
}

/// The steps 2 to 6 of 15, one time. A new file takes the path only when
/// no file is there (a hard link); an update takes it only when the file
/// still has the bytes that the tool read. Else the steps run again.
fn attempt(path: &Path, folder: &Path, text: &str, between: &mut dyn FnMut()) -> Step {
    let failed =
        |before: Option<String>, error: io::Error| Step::Done(Outcome::Failed { before, error });
    let bytes = match read_skill(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let temporary = match Temporary::write(folder, text.as_bytes(), FILE_MODE) {
                Ok(temporary) => temporary,
                Err(error) => return failed(None, error),
            };
            between();
            return match temporary.link_new(path, text.as_bytes(), FILE_MODE) {
                Ok(()) => Step::Done(Outcome::Installed),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Step::Again(None),
                Err(error) => failed(None, error),
            };
        }
        Err(error) => return failed(None, error),
        Ok(Found::NotFile) => return Step::Done(Outcome::NotFile),
        Ok(Found::File(bytes)) => bytes,
    };
    let Some(before) = mark(&bytes) else {
        return Step::Done(Outcome::Foreign);
    };
    if bytes == text.as_bytes() {
        return Step::Done(Outcome::Unchanged { before });
    }
    let temporary = match Temporary::write(folder, text.as_bytes(), FILE_MODE) {
        Ok(temporary) => temporary,
        Err(error) => return failed(Some(before), error),
    };
    between();
    match read_skill(path) {
        Ok(Found::File(now)) if now == bytes => {}
        _ => return Step::Again(Some(before)),
    }
    match temporary.rename(path) {
        Ok(()) => Step::Done(Outcome::Updated { before }),
        Err(error) => failed(Some(before), error),
    }
}

#[cfg(test)]
mod tests;
