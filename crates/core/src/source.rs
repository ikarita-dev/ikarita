//! The bytes of the files of a tree. The core reads the files of a tree
//! to compute their hashes (07a); it writes no file (16a).

use std::io;
use std::path::PathBuf;

/// Gives the bytes of a file of the tree, by its path from the root.
pub trait FileBytes: Sync {
    /// The bytes of the file.
    ///
    /// # Errors
    ///
    /// The error of the system when the file cannot be read.
    fn bytes(&self, path: &str) -> io::Result<Vec<u8>>;
}

/// The files of a tree on the disk, under its absolute root folder.
#[derive(Clone, Debug)]
pub struct DiskFiles {
    root: PathBuf,
}

impl DiskFiles {
    /// The files under the root folder of a tree.
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        DiskFiles { root }
    }
}

impl FileBytes for DiskFiles {
    fn bytes(&self, path: &str) -> io::Result<Vec<u8>> {
        std::fs::read(self.root.join(path))
    }
}
