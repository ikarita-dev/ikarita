//! The gitlinks of the index (`git ls-files --stage`), for the safety
//! rule of the map folder (09a, step 1): a submodule at a path, also one
//! that is not checked out, whose folder is empty.

use std::path::Path;

use super::{Git, GitError, succeeded};

/// The mode of a gitlink in the index.
const GITLINK: &[u8] = b"160000 ";

impl Git {
    /// The path (from the root) of each gitlink of the index at the path
    /// or below it, sorted in byte order: `git --literal-pathspecs
    /// ls-files -z --stage -- <path>`. A path that is not valid UTF-8 is
    /// given with the replacement character.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn gitlinks(&self, root: &Path, path: &str) -> Result<Vec<String>, GitError> {
        const COMMAND: &str = "git ls-files";
        let args = [
            "--literal-pathspecs",
            "ls-files",
            "-z",
            "--stage",
            "--",
            path,
        ];
        let finished = succeeded(self.call(root, &args, COMMAND)?, COMMAND)?;
        // Each entry is `<mode> <object> <stage>\t<path>`.
        let mut found: Vec<String> = finished
            .stdout
            .split(|byte| *byte == 0)
            .filter(|entry| entry.starts_with(GITLINK))
            .filter_map(|entry| {
                let at = entry.iter().position(|byte| *byte == b'\t')?;
                Some(String::from_utf8_lossy(&entry[at + 1..]).into_owned())
            })
            .collect();
        found.sort();
        found.dedup();
        Ok(found)
    }
}
