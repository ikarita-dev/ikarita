//! A temporary file of the tool outside the map folder (the skill, 15;
//! the page of `open`, 10c):
//! written and synced, then given its path by a hard link that never
//! replaces a file, or by a rename. A signal deletes it.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::{pending, random_name};

/// A temporary file of the tool (`.<name>-<16 hexadecimal digits>.tmp`)
/// with its bytes, written and synced. A signal deletes it while it is
/// there; when the value is dropped, the file is deleted.
pub struct Temporary {
    /// The path, until a rename gives the file its own name.
    path: Option<PathBuf>,
}

impl Temporary {
    /// Writes the bytes to a new temporary file in the folder, with the
    /// mode.
    ///
    /// # Errors
    ///
    /// The error of the system when the file cannot be made or written.
    pub fn write(folder: &Path, bytes: &[u8], mode: u32) -> io::Result<Temporary> {
        Temporary::write_named(folder, &random_name()?, bytes, Some(mode))
    }

    /// Writes the bytes to a new temporary file with the name in the
    /// folder: with the mode, or with no mode the normal mode of a new
    /// file (0666 with the umask), as the page of `open --out` (10c).
    ///
    /// # Errors
    ///
    /// The error of the system when the file cannot be made or written.
    pub fn write_named(
        folder: &Path,
        name: &str,
        bytes: &[u8],
        mode: Option<u32>,
    ) -> io::Result<Temporary> {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let path = folder.join(name);
        let mut file = {
            let mut held = pending();
            let file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(mode.unwrap_or(0o666))
                .open(&path)?;
            held.push(path.clone());
            file
        };
        let temporary = Temporary { path: Some(path) };
        file.write_all(bytes)?;
        if let Some(mode) = mode {
            file.set_permissions(fs::Permissions::from_mode(mode))?;
        }
        file.sync_all()?;
        Ok(temporary)
    }

    /// Gives the file the path, only when no file is there: a hard link,
    /// which never replaces a file (`AlreadyExists`). On a file system
    /// with no hard link (exFAT, FAT), a new file made with `O_EXCL` gets
    /// the bytes. Then the temporary name is deleted.
    ///
    /// # Errors
    ///
    /// The error of the system; `AlreadyExists` when a file is there.
    pub fn link_new(self, path: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
        self.link_new_with(path, bytes, mode, |from, to| fs::hard_link(from, to))
    }

    /// `link_new` with the function of the link (a test gives one that
    /// fails).
    pub(crate) fn link_new_with(
        self,
        path: &Path,
        bytes: &[u8],
        mode: u32,
        link: impl Fn(&Path, &Path) -> io::Result<()>,
    ) -> io::Result<()> {
        let Some(temporary) = &self.path else {
            return Ok(());
        };
        match link(temporary, path) {
            Err(error) if no_hard_link(&error) => create_new(path, bytes, mode),
            other => other,
        }
    }

    /// Renames the file to the path. The rename replaces the entry at the
    /// path and never follows a symbolic link there.
    ///
    /// # Errors
    ///
    /// The error of the system.
    pub fn rename(mut self, path: &Path) -> io::Result<()> {
        let mut held = pending();
        if let Some(temporary) = &self.path {
            fs::rename(temporary, path)?;
            held.retain(|other| other != temporary);
        }
        self.path = None;
        Ok(())
    }
}

/// True for the errors of a file system that has no hard link: not
/// supported (`ENOTSUP`, `EOPNOTSUPP`), not permitted (`EPERM`), or
/// another device (`EXDEV`).
fn no_hard_link(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::Unsupported
            | io::ErrorKind::PermissionDenied
            | io::ErrorKind::CrossesDevices
    )
}

/// Makes a new file with the bytes and the mode, only when no file is at
/// the path (`O_EXCL`). A signal during the write deletes it; when the
/// write fails, the tool deletes the file that it made.
fn create_new(path: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let mut file = {
        let mut held = pending();
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(mode)
            .open(path)?;
        held.push(path.to_path_buf());
        file
    };
    let written = file
        .write_all(bytes)
        .and_then(|()| file.set_permissions(fs::Permissions::from_mode(mode)))
        .and_then(|()| file.sync_all());
    drop(file);
    let mut held = pending();
    if written.is_err() {
        let _ = fs::remove_file(path);
    }
    held.retain(|other| other != path);
    written
}

impl Drop for Temporary {
    fn drop(&mut self) {
        if let Some(temporary) = self.path.take() {
            let mut held = pending();
            let _ = fs::remove_file(&temporary);
            held.retain(|other| *other != temporary);
        }
    }
}
