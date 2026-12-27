//! The blob of one path in an index (11c, "The versions"): the hook
//! changes the line of the version of the CI job file in the index, and
//! never runs `git add` on it, so an unstaged edit stays unstaged.

use std::fs;
use std::path::Path;

use super::programs::Programs;
use super::temp::write_error;
use super::{Git, GitError, succeeded};

/// The entry of one path in an index: its mode (for example `100644`),
/// the hash of its blob, and the bytes of the blob.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexBlob {
    pub mode: String,
    pub hash: String,
    pub bytes: Vec<u8>,
}

impl Git {
    /// The regular file of the path in the index (the index of the tool,
    /// or the index of the environment): `git ls-files -s -z`, then
    /// `git cat-file blob`. None when the index has no regular file there
    /// at stage 0 (no entry, a link, a gitlink or a conflict).
    ///
    /// # Errors
    ///
    /// `Failed` when a call fails.
    pub fn index_blob(
        &self,
        top: &Path,
        index: Option<&Path>,
        path: &str,
    ) -> Result<Option<IndexBlob>, GitError> {
        const COMMAND: &str = "git ls-files";
        let args = ["--literal-pathspecs", "ls-files", "-s", "-z", "--", path];
        let more = Self::index_var(index);
        let finished = succeeded(self.call_with(top, &args, COMMAND, &more, None)?, COMMAND)?;
        let text = String::from_utf8_lossy(&finished.stdout);
        let entries: Vec<&str> = text.split('\0').filter(|entry| !entry.is_empty()).collect();
        let [entry] = entries[..] else {
            return Ok(None);
        };
        let Some((head, name)) = entry.split_once('\t') else {
            return Ok(None);
        };
        let fields: Vec<&str> = head.split(' ').collect();
        let [mode, hash, "0"] = fields[..] else {
            return Ok(None);
        };
        if name != path || !matches!(mode, "100644" | "100755") {
            return Ok(None);
        }
        let bytes = self.blob(top, hash)?;
        Ok(Some(IndexBlob {
            mode: mode.to_owned(),
            hash: hash.to_owned(),
            bytes,
        }))
    }

    /// The hash of the blob of the path in the revision
    /// (`git rev-parse -q --verify <revision>:<path>`), or None.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn blob_hash(
        &self,
        top: &Path,
        revision: &str,
        path: &str,
    ) -> Result<Option<String>, GitError> {
        self.revision(top, &format!("{revision}:{path}"))
    }

    /// The bytes of a blob (`git cat-file blob <hash>`).
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn blob(&self, top: &Path, hash: &str) -> Result<Vec<u8>, GitError> {
        const COMMAND: &str = "git cat-file";
        let args = ["cat-file", "blob", hash];
        Ok(succeeded(self.call(top, &args, COMMAND)?, COMMAND)?.stdout)
    }

    /// Writes the bytes as a blob (`git hash-object -w --no-filters`) and
    /// puts it at the path of the index with the mode
    /// (`git update-index --add --cacheinfo`); a path that the index does
    /// not have yet is added. The working folder does not change.
    ///
    /// # Errors
    ///
    /// `Failed` when a call fails, `Write` for the temporary file.
    pub fn set_index_blob(
        &self,
        top: &Path,
        index: Option<&Path>,
        path: &str,
        mode: &str,
        bytes: &[u8],
    ) -> Result<(), GitError> {
        let folder = self.temp_folder(top)?;
        let file = folder.path().join("blob");
        fs::write(&file, bytes).map_err(|error| write_error(&file, &error))?;
        const HASH: &str = "git hash-object";
        let file_text = file.to_string_lossy();
        let args = ["hash-object", "-w", "--no-filters", "--", &file_text];
        let finished = succeeded(self.call(top, &args, HASH)?, HASH)?;
        let hash = String::from_utf8_lossy(&finished.stdout).trim().to_owned();
        self.set_index_entry(top, index, path, mode, &hash)
    }

    /// Puts the blob of the hash at the path of the index with the mode
    /// (`git update-index --add --cacheinfo <mode>,<hash>,<path>`).
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn set_index_entry(
        &self,
        top: &Path,
        index: Option<&Path>,
        path: &str,
        mode: &str,
        hash: &str,
    ) -> Result<(), GitError> {
        const UPDATE: &str = "git update-index";
        let info = format!("{mode},{hash},{path}");
        let args = ["update-index", "--add", "--cacheinfo", &info];
        let more = Self::index_var(index);
        let finished = self.call_as(Programs::Kept, top, &args, UPDATE, &more, None)?;
        succeeded(finished, UPDATE)?;
        Ok(())
    }
}
