//! The read of a small regular file that can be hostile: a symbolic link,
//! a FIFO, a socket or a device at its path is not read, the read never
//! waits, and it stops after the limit. The runner reads a toolchain file
//! with it, and the tool reads a `SKILL.md` with it (15).

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use rustix::fs::{Mode, OFlags};

/// The first bytes of the regular file at the path, at most `limit + 1`,
/// so that the caller sees a file over the limit. `None` when the path is
/// not a regular file: the type is checked before the open (no open of a
/// socket or a device) and again on the open file, which opens without
/// following a symbolic link and without blocking.
///
/// # Errors
///
/// The error of the system; `NotFound` when nothing is at the path.
pub fn read_regular(path: &Path, limit: u64) -> io::Result<Option<Vec<u8>>> {
    if !std::fs::symlink_metadata(path)?.is_file() {
        return Ok(None);
    }
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC | OFlags::NOCTTY;
    let file = match rustix::fs::open(path, flags, Mode::empty()) {
        Ok(file) => File::from(file),
        // A symbolic link came at the path after the first check.
        Err(rustix::io::Errno::LOOP) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    if !file.metadata()?.is_file() {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    file.take(limit.saturating_add(1)).read_to_end(&mut bytes)?;
    Ok(Some(bytes))
}

#[cfg(test)]
mod tests;
