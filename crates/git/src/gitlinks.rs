//! The gitlinks of the index (`git ls-files --stage`), for the safety
//! rule of the map folder (09a, step 1): a submodule at a path in any
//! letter case, also one that is not checked out, whose folder is empty.

use std::path::Path;

use super::history::{NO_GLOBAL_MAGIC, variables};
use super::{Git, GitError, succeeded};

/// The mode of a gitlink in the index.
const GITLINK: &[u8] = b"160000 ";

impl Git {
    /// The path (from the root) of each gitlink of the index at the path
    /// or below it, in any letter case of the path (ASCII), sorted in byte
    /// order: `git ls-files -z --stage -- :(top,literal,icase)<path>`,
    /// with no global pathspec magic. On a disk that ignores the letter
    /// case, `Docs` of the index is the folder `docs`; the caller decides
    /// that with the disk (09a, the safety rule, step 1). A path that is
    /// not valid UTF-8 is given with the replacement character.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn gitlinks(&self, root: &Path, path: &str) -> Result<Vec<String>, GitError> {
        self.links(root, &[&format!(":(top,literal,icase){path}")])
    }

    /// The path (from the root) of each submodule of the index, sorted.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn submodules(&self, root: &Path) -> Result<Vec<String>, GitError> {
        self.links(root, &[])
    }

    fn links(&self, root: &Path, paths: &[&str]) -> Result<Vec<String>, GitError> {
        const COMMAND: &str = "git ls-files";
        let args = [&["ls-files", "-z", "--stage", "--"], paths].concat();
        let more = variables(&NO_GLOBAL_MAGIC);
        let called = self.call_with(root, &args, COMMAND, &more, None)?;
        let finished = succeeded(called, COMMAND)?;
        Ok(links_of(&finished.stdout))
    }
}

/// The path of each gitlink in the output of `git ls-files -z --stage`,
/// sorted: each entry is `<mode> <object> <stage>\t<path>`.
pub(crate) fn links_of(stdout: &[u8]) -> Vec<String> {
    let mut found: Vec<String> = stdout
        .split(|byte| *byte == 0)
        .filter(|entry| entry.starts_with(GITLINK))
        .filter_map(|entry| {
            let at = entry.iter().position(|byte| *byte == b'\t')?;
            Some(String::from_utf8_lossy(&entry[at + 1..]).into_owned())
        })
        .collect();
    found.sort();
    found.dedup();
    found
}
