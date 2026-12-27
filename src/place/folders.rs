//! The read of many files below one trusted folder (09a): the handle of a
//! folder stays open for all the files in it, so that a map with thousands of
//! pages does not open the same folders again for each page. The rules are the
//! ones of `Place`: no symbolic link is followed below the trusted folder.

use std::io::Read as _;
use std::os::fd::OwnedFd;
use std::path::Path;

use rustix::fs::{Mode, OFlags};

use super::{FOLDER, enter, kind, open_regular};

/// A folder on the way to the last file, by its name in the one before it.
struct Open {
    name: String,
    folder: OwnedFd,
}

/// The open folders on the way to the last file that was read.
pub struct Folders {
    /// The trusted folder; none when it cannot be opened.
    top: Option<OwnedFd>,
    open: Vec<Open>,
}

impl Folders {
    #[must_use]
    pub fn new(root: &Path) -> Folders {
        Folders {
            top: rustix::fs::open(root, FOLDER, Mode::empty()).ok(),
            open: Vec::new(),
        }
    }

    /// The first bytes of a regular file, at most `limit` and one more. None
    /// when the file is not a plain case: it is missing or not a regular file,
    /// it or a folder on its way cannot be opened, or such a folder is a link
    /// or holds `.git` (another git repository). The caller then looks what it
    /// is with the one rule for one file.
    pub fn read(&mut self, path: &str, limit: u64) -> Option<Vec<u8>> {
        let (folders, name) = path.rsplit_once('/').unwrap_or(("", path));
        let names: Vec<&str> = folders.split('/').filter(|name| !name.is_empty()).collect();
        let same = self.open.iter().zip(&names);
        let same = same.take_while(|(open, name)| open.name == **name).count();
        self.open.truncate(same);
        for name in names.iter().chain([&name]) {
            if matches!(*name, "" | "." | "..") {
                return None;
            }
        }
        for name in &names[same..] {
            let folder = enter(self.last()?, name).ok()?;
            if kind(&folder, ".git").is_some() {
                return None;
            }
            let name = (*name).to_owned();
            self.open.push(Open { name, folder });
        }
        let file = open_regular(self.last()?, name, OFlags::RDONLY).ok()??;
        let mut bytes = Vec::new();
        let mut file = file.take(limit.saturating_add(1));
        file.read_to_end(&mut bytes).ok()?;
        Some(bytes)
    }

    fn last(&self) -> Option<&OwnedFd> {
        let last = self.open.last().map(|open| &open.folder);
        last.or(self.top.as_ref())
    }
}

#[cfg(test)]
mod tests;
