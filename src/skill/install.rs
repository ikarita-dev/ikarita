//! The installation of the skill in one target (15, "The steps for each
//! target"). The tool never overwrites a `SKILL.md` that it did not
//! write, never writes through a symbolic link at `SKILL.md`, and never
//! changes or deletes another file of the folder.

use std::fs::{self, DirBuilder};
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;

use super::mark::mark;
use crate::write::replace_file;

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

/// Installs the text at the path of `SKILL.md`.
#[must_use]
pub fn install(path: &Path, text: &str) -> Outcome {
    let failed = |before: Option<String>, error: io::Error| Outcome::Failed { before, error };
    if let Some(folder) = path.parent() {
        // A folder of the path can be a symbolic link to a folder; the
        // tool follows it.
        let made = DirBuilder::new()
            .recursive(true)
            .mode(FOLDER_MODE)
            .create(folder);
        if let Err(error) = made {
            return failed(None, error);
        }
    }
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            match replace_file(path, text.as_bytes(), FILE_MODE) {
                Ok(()) => Outcome::Installed,
                Err(error) => failed(None, error),
            }
        }
        Err(error) => failed(None, error),
        Ok(meta) if !meta.file_type().is_file() => Outcome::NotFile,
        Ok(_) => {
            let bytes = match fs::read(path) {
                Ok(bytes) => bytes,
                Err(error) => return failed(None, error),
            };
            let Some(before) = mark(&bytes) else {
                return Outcome::Foreign;
            };
            if bytes == text.as_bytes() {
                return Outcome::Unchanged { before };
            }
            match replace_file(path, text.as_bytes(), FILE_MODE) {
                Ok(()) => Outcome::Updated { before },
                Err(error) => failed(Some(before), error),
            }
        }
    }
}
