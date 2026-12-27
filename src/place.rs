//! A file below a trusted folder, reached through the handle of each folder
//! on its way (09a, 13a): no symbolic link is followed, so nothing is read,
//! written or deleted outside of the trusted folder, also when a folder is
//! replaced by a link during the run. The trusted folder is the root of the
//! working folder or the git folder; it can be a link itself.

use std::fs::File;
use std::io::{self, Read as _, Write as _};
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};

use rustix::fs::{AtFlags, Dir, FileType, Mode, OFlags};
use rustix::io::Errno;

/// The words of a folder on the way that is a link.
pub const LINK_ON_WAY: &str = "a folder on its path is a symbolic link";

mod folders;

pub use folders::Folders;

const FOLDER: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::CLOEXEC);

/// The open folder of a file, and the name of the file in it.
pub struct Place {
    folder: OwnedFd,
    name: String,
}

/// The mode that a new file or folder has before the umask.
fn mode(bits: u32) -> Mode {
    // A mode has 16 bits on macOS and 32 on Linux.
    Mode::from_raw_mode(bits as _)
}

fn is(folder: &OwnedFd, name: &str, wanted: FileType) -> bool {
    kind(folder, name) == Some(wanted)
}

fn kind(folder: &OwnedFd, name: &str) -> Option<FileType> {
    let stat = rustix::fs::statat(folder, name, AtFlags::SYMLINK_NOFOLLOW).ok()?;
    Some(FileType::from_raw_mode(stat.st_mode))
}

/// The folder in the open folder, when it is a real one.
fn enter(folder: &OwnedFd, name: &str) -> io::Result<OwnedFd> {
    let flags = FOLDER.union(OFlags::NOFOLLOW);
    rustix::fs::openat(folder, name, flags, Mode::empty()).map_err(|error| {
        match kind(folder, name) {
            Some(FileType::Symlink) => io::Error::other(LINK_ON_WAY),
            Some(FileType::Directory) | None => error.into(),
            Some(_) => io::Error::other("a file is where a folder must be"),
        }
    })
}

/// The regular file of the name in the open folder; `None` for a thing that is
/// not a regular file.
fn open_regular(folder: &OwnedFd, name: &str, access: OFlags) -> io::Result<Option<File>> {
    match kind(folder, name) {
        Some(FileType::Symlink) => return Err(io::Error::other("it is a symbolic link")),
        // The type comes first: no open of a socket or a device.
        Some(kind) if kind != FileType::RegularFile => return Ok(None),
        _ => {}
    }
    let flags = access | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC | OFlags::NOCTTY;
    let file = File::from(rustix::fs::openat(folder, name, flags, Mode::empty())?);
    Ok(file.metadata()?.is_file().then_some(file))
}

impl Place {
    /// The place of the path (from the root, with `/`).
    ///
    /// # Errors
    ///
    /// `NotFound` for a missing folder; the words for a link or a file that
    /// is on the way; the error of the system.
    pub fn open(root: &Path, path: &str) -> io::Result<Place> {
        Place::walk(root, path, None)
    }

    /// As `open`, and makes the missing folders; `made` gets each new one.
    ///
    /// # Errors
    ///
    /// As `open`.
    pub fn make(root: &Path, path: &str, mut made: impl FnMut(PathBuf)) -> io::Result<Place> {
        Place::walk(root, path, Some(&mut made))
    }

    fn walk(
        root: &Path,
        path: &str,
        mut made: Option<&mut dyn FnMut(PathBuf)>,
    ) -> io::Result<Place> {
        let mut pieces: Vec<&str> = path.split('/').collect();
        let name = pieces.pop().unwrap_or_default().to_owned();
        if pieces
            .iter()
            .chain([&name.as_str()])
            .any(|piece| matches!(*piece, "" | "." | ".."))
        {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut folder = rustix::fs::open(root, FOLDER, Mode::empty())?;
        let mut at = root.to_path_buf();
        for piece in pieces {
            at.push(piece);
            if let Some(made) = &mut made
                && kind(&folder, piece).is_none()
            {
                match rustix::fs::mkdirat(&folder, piece, mode(0o777)) {
                    Ok(()) => made(at.clone()),
                    // Another run made it at the same time.
                    Err(Errno::EXIST) => {}
                    Err(error) => return Err(error.into()),
                }
            }
            folder = enter(&folder, piece)?;
        }
        Ok(Place { folder, name })
    }

    /// An error when a link or a folder is at the place of the file.
    ///
    /// # Errors
    ///
    /// The words for what is there.
    pub fn is_for_a_file(&self) -> io::Result<()> {
        match kind(&self.folder, &self.name) {
            Some(FileType::Symlink) => Err(io::Error::other("it is a symbolic link")),
            Some(FileType::Directory) => Err(io::Error::other("it is a folder")),
            _ => Ok(()),
        }
    }

    /// The first bytes of the file, at most `limit` and one more; `None` for
    /// a thing that is not a regular file. The open waits for nothing.
    ///
    /// # Errors
    ///
    /// `NotFound`; the words for a link; the error of the system.
    pub fn read(&self, limit: u64) -> io::Result<Option<Vec<u8>>> {
        let Some(file) = self.open_file(OFlags::RDONLY)? else {
            return Ok(None);
        };
        let mut bytes = Vec::new();
        file.take(limit.saturating_add(1)).read_to_end(&mut bytes)?;
        Ok(Some(bytes))
    }

    /// The bytes of the file; a file over the limit is not read.
    ///
    /// # Errors
    ///
    /// As `read`, and the words for a file that is too large.
    pub fn read_all(&self, limit: u64) -> io::Result<Vec<u8>> {
        let file = self.open_file(OFlags::RDONLY)?;
        let file = file.ok_or_else(|| io::Error::other("it is not a regular file"))?;
        let mut bytes = Vec::new();
        if file.metadata()?.len() <= limit {
            file.take(limit.saturating_add(1)).read_to_end(&mut bytes)?;
            if bytes.len() as u64 <= limit {
                return Ok(bytes);
            }
        }
        Err(io::Error::other("it is too large"))
    }

    /// The regular file at the place, for a read or for its times.
    ///
    /// # Errors
    ///
    /// As `read`.
    pub fn open_file(&self, access: OFlags) -> io::Result<Option<File>> {
        open_regular(&self.folder, &self.name, access)
    }

    /// Opens the file for a lock, and makes it when it is missing.
    ///
    /// # Errors
    ///
    /// The error of the system, also for a link.
    pub fn open_lock(&self) -> io::Result<File> {
        // Two runs can make the file at the same time. On macOS, `openat`
        // with `O_CREAT` and no `O_EXCL` then fails with "not found" in one.
        for _ in 0..100 {
            match self.open_file(OFlags::RDWR) {
                Ok(Some(file)) => return Ok(file),
                Ok(None) => return Err(io::Error::other("it is not a regular file")),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
            match self.create_new(b"", 0o600) {
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                made => return made,
            }
        }
        Err(io::ErrorKind::NotFound.into())
    }

    /// Makes the file with the bytes; an error when something is there.
    /// `bits` is its mode before the umask.
    ///
    /// # Errors
    ///
    /// The error of the system; then no new file stays.
    pub fn create_new(&self, bytes: &[u8], bits: u32) -> io::Result<File> {
        let flags = OFlags::RDWR | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW;
        let flags = flags | OFlags::CLOEXEC;
        let file = rustix::fs::openat(&self.folder, &self.name, flags, mode(bits))?;
        let mut file = File::from(file);
        if let Err(error) = file.write_all(bytes) {
            let _ = self.remove();
            return Err(error);
        }
        Ok(file)
    }

    /// The place of another file of the same folder.
    ///
    /// # Errors
    ///
    /// The error of the system.
    pub fn beside(&self, name: &str) -> io::Result<Place> {
        Ok(Place {
            folder: self.folder.try_clone()?,
            name: name.to_owned(),
        })
    }

    /// Gives the file `from` of the same folder this name. It replaces what
    /// is there and follows no link.
    ///
    /// # Errors
    ///
    /// The error of the system.
    pub fn take_from(&self, from: &str) -> io::Result<()> {
        Ok(rustix::fs::renameat(
            &self.folder,
            from,
            &self.folder,
            &self.name,
        )?)
    }

    /// Gives the file `from` of the same folder this name too, and never
    /// replaces what is there.
    ///
    /// # Errors
    ///
    /// `AlreadyExists`; the error of the system.
    pub fn link_from(&self, from: &str) -> io::Result<()> {
        let flags = AtFlags::empty();
        Ok(rustix::fs::linkat(
            &self.folder,
            from,
            &self.folder,
            &self.name,
            flags,
        )?)
    }

    /// Deletes the file, or the link.
    ///
    /// # Errors
    ///
    /// The error of the system.
    pub fn remove(&self) -> io::Result<()> {
        Ok(rustix::fs::unlinkat(
            &self.folder,
            &self.name,
            AtFlags::empty(),
        )?)
    }

    /// Deletes the folder, only when it is empty.
    ///
    /// # Errors
    ///
    /// The error of the system.
    pub fn remove_folder(&self) -> io::Result<()> {
        Ok(rustix::fs::unlinkat(
            &self.folder,
            &self.name,
            AtFlags::REMOVEDIR,
        )?)
    }

    /// The names in the folder at the place, each with true for a real
    /// folder; none when the place is not a real folder. A name that is not
    /// UTF-8 is left out.
    #[must_use]
    pub fn entries(&self) -> Vec<(String, bool)> {
        let Ok(folder) = enter(&self.folder, &self.name) else {
            return Vec::new();
        };
        let entries = Dir::read_from(&folder).into_iter().flatten().flatten();
        let names = entries.filter_map(|entry| entry.file_name().to_str().ok().map(str::to_owned));
        names
            .filter(|name| name != "." && name != "..")
            .map(|name| {
                let is_folder = is(&folder, &name, FileType::Directory);
                (name, is_folder)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
