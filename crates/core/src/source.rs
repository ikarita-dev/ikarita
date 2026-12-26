//! The bytes of the files of a tree. The core reads the files of a tree
//! to compute their hashes (07a); it writes no file (16a).

use std::collections::BTreeMap;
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

    /// The files whose content the tree can compare with no read: a text for
    /// each that is the same in two trees when the content is the same. Each
    /// other file is compared by the hash of its bytes.
    ///
    /// # Errors
    ///
    /// A file whose text cannot be made.
    fn known(&self, _paths: &[&str]) -> Result<BTreeMap<String, String>, NotRead> {
        Ok(BTreeMap::new())
    }

    /// Gives a reader of the bytes of each file to `read`, one after the
    /// other, so that a large file is never all in memory. The order is not
    /// the one of `paths`. The default reads all the bytes with `bytes`.
    ///
    /// # Errors
    ///
    /// The first file that cannot be read, with the error of the system or
    /// of `read`.
    fn each(&self, paths: &[&str], read: &mut ReadFile<'_>) -> Result<(), NotRead> {
        for path in paths {
            self.bytes(path)
                .and_then(|bytes| read(path, &mut bytes.as_slice()))
                .map_err(|error| NotRead::new(path, &error))?;
        }
        Ok(())
    }
}

/// Reads the content of a file, by its path.
pub type ReadFile<'a> = dyn FnMut(&str, &mut dyn io::Read) -> io::Result<()> + 'a;

/// A file that cannot be read, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotRead {
    pub path: String,
    pub message: String,
}

impl NotRead {
    /// The file at the path, with the error of the system.
    #[must_use]
    pub fn new(path: &str, error: &io::Error) -> Self {
        NotRead {
            path: path.to_owned(),
            message: error.to_string(),
        }
    }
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

    fn each(&self, paths: &[&str], read: &mut ReadFile<'_>) -> Result<(), NotRead> {
        for path in paths {
            std::fs::File::open(self.root.join(path))
                .and_then(|mut file| read(path, &mut file))
                .map_err(|error| NotRead::new(path, &error))?;
        }
        Ok(())
    }
}
