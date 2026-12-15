//! The lock of the installation of the hooks (11b, "Installing the
//! hooks"): one installation at a time in a clone, so that two commands
//! at the same time never move the hook of the repository twice. The
//! lock is an exclusive `flock` on `<git common dir>/<name>-hooks.lock`;
//! the system frees it when the process ends, so a crash leaves no stale
//! lock. The file is removed before the lock is freed.

use std::fs::{self, File, TryLockError};
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ikarita_model::NAME;
use rustix::fs::{Mode, OFlags};

/// How long an installation waits for the lock of another one.
const WAIT: Duration = Duration::from_secs(5);

/// The path of the lock file of the clone.
#[must_use]
pub fn lock_path(common: &Path) -> PathBuf {
    common.join(format!("{NAME}-hooks.lock"))
}

/// The held lock: it removes its file, then frees the lock, when dropped.
pub struct InstallLock {
    path: PathBuf,
    _file: File,
}

impl Drop for InstallLock {
    fn drop(&mut self) {
        // The file closes after this, which frees the lock: a process that
        // waits on the removed file sees that its file is not at the path,
        // and opens the path again.
        let _ = fs::remove_file(&self.path);
    }
}

/// Opens the lock file with no symbolic link followed, and makes it when
/// it does not exist.
fn open(path: &Path) -> io::Result<File> {
    let flags = OFlags::RDWR | OFlags::CREATE | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let fd = rustix::fs::open(path, flags, Mode::from_raw_mode(0o644))?;
    Ok(File::from(fd))
}

/// True when the open file is the file at the path now.
fn at_path(file: &File, path: &Path) -> io::Result<bool> {
    let open = file.metadata()?;
    Ok(fs::symlink_metadata(path)
        .is_ok_and(|meta| meta.dev() == open.dev() && meta.ino() == open.ino()))
}

/// Takes the lock at the path, waiting at most `WAIT` for another holder.
/// `None` when another holder kept it for the whole wait.
///
/// # Errors
///
/// The error of the system.
pub fn take(path: &Path) -> io::Result<Option<InstallLock>> {
    let start = Instant::now();
    loop {
        let file = open(path)?;
        match file.try_lock() {
            Ok(()) => {
                if at_path(&file, path)? {
                    return Ok(Some(InstallLock {
                        path: path.to_path_buf(),
                        _file: file,
                    }));
                }
                // The holder before removed this file: open the path again.
            }
            Err(TryLockError::WouldBlock) => {
                if start.elapsed() >= WAIT {
                    return Ok(None);
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(TryLockError::Error(error)) => return Err(error),
        }
    }
}
