//! The text files that a reader reads as data (a manifest, a template, a
//! schema), with one limit of size, so that a huge file never fills the
//! memory (03a).

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The most bytes of a file that a reader reads as data.
pub const DATA_LIMIT: u64 = 10_000_000;

/// The reason of a manifest over the limit.
pub const TOO_LARGE: &str = "it is larger than 10000000 bytes (10 MB)";

/// The start of a file: at most `limit` bytes.
///
/// # Errors
///
/// The error of the system.
pub fn read_start(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?.take(limit).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// The text files under a folder. It keeps the paths of the files that are
/// over the limit, so that the reader can say so.
#[derive(Debug)]
pub struct DataFiles {
    root: PathBuf,
    large: Mutex<BTreeSet<String>>,
}

impl DataFiles {
    #[must_use]
    pub fn new(root: &Path) -> Self {
        DataFiles {
            root: root.to_owned(),
            large: Mutex::default(),
        }
    }

    fn paths(&self) -> MutexGuard<'_, BTreeSet<String>> {
        self.large.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The text of a file, or `None` when it cannot be read, is not UTF-8,
    /// or is over the limit.
    #[must_use]
    pub fn text(&self, path: &str) -> Option<String> {
        let bytes = read_start(&self.root.join(path), DATA_LIMIT + 1).ok()?;
        if bytes.len() as u64 > DATA_LIMIT {
            self.paths().insert(path.to_owned());
            return None;
        }
        String::from_utf8(bytes).ok()
    }

    /// The files over the limit that `text` had to read, sorted.
    #[must_use]
    pub fn large(&self) -> Vec<String> {
        self.paths().iter().cloned().collect()
    }
}
