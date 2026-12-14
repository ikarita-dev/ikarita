//! The temporary folders of the tool (13a, "The export", "The cleanup"):
//! `<name>-<16 random hexadecimal digits>` with mode 700 in the temporary
//! folder of the system, never inside the repository. Each folder is
//! deleted with all its files when its value is dropped, and on a signal
//! (`remove_temporary_folders`).

use std::fs::{self, DirBuilder};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::{Git, GitError};

/// Each temporary folder that exists now.
static LIVE: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

fn live() -> MutexGuard<'static, Vec<PathBuf>> {
    LIVE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Deletes each temporary folder of the tool that exists now. The handler
/// of `SIGINT`, `SIGTERM` and `SIGHUP` calls it before the tool stops.
pub fn remove_temporary_folders() {
    let mut folders = live();
    for folder in folders.iter() {
        let _ = fs::remove_dir_all(folder);
    }
    folders.clear();
}

/// A temporary folder of the tool, deleted when it is dropped.
#[derive(Debug)]
pub struct TempFolder {
    path: PathBuf,
}

impl TempFolder {
    /// The folder.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let mut folders = live();
        // `remove_dir_all` never follows a symbolic link.
        let _ = fs::remove_dir_all(&self.path);
        folders.retain(|folder| *folder != self.path);
    }
}

impl Git {
    /// The temporary folder of the system: `TMPDIR` of the environment
    /// when it is an absolute path, else `/tmp` (13a).
    fn system_temporary(&self) -> PathBuf {
        self.var("TMPDIR")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .unwrap_or_else(|| PathBuf::from("/tmp"))
    }

    /// Makes a new temporary folder with mode 700, outside the worktree
    /// `top`: when the temporary folder of the system is inside it (after
    /// symbolic links), or cannot be resolved, the folder goes to `/tmp`
    /// (a `cargo` command in a folder inside the repository could find
    /// the `Cargo.toml` of the repository, 13a).
    ///
    /// # Errors
    ///
    /// `Write` when the folder cannot be made.
    pub fn temp_folder(&self, top: &Path) -> Result<TempFolder, GitError> {
        let mut base = self.system_temporary();
        let inside = match (fs::canonicalize(&base), fs::canonicalize(top)) {
            (Ok(base), Ok(top)) => base.starts_with(top),
            _ => true,
        };
        if inside || base.starts_with(top) {
            base = PathBuf::from("/tmp");
        }
        let mut bytes = [0u8; 8];
        let path = match getrandom::fill(&mut bytes) {
            Ok(()) => {
                let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
                base.join(format!("{}-{hex}", self.name))
            }
            Err(error) => {
                return Err(GitError::Write {
                    path: base,
                    message: format!("no random number for a folder name: {error}"),
                });
            }
        };
        let mut folders = live();
        DirBuilder::new()
            .mode(0o700)
            .create(&path)
            .map_err(|error| write_error(&path, &error))?;
        folders.push(path.clone());
        Ok(TempFolder { path })
    }
}

/// The error `Write` of an error of the system, without its number.
pub(crate) fn write_error(path: &Path, error: &std::io::Error) -> GitError {
    let text = error.to_string();
    let message = match text.rfind(" (os error ") {
        Some(at) if text.ends_with(')') => text[..at].to_owned(),
        _ => text,
    };
    GitError::Write {
        path: path.to_path_buf(),
        message,
    }
}
