//! The calls on an index (11a, 11d): the fast path of the hook, the tree
//! of an index, the paths that the tool adds, the unmerged paths, and the
//! repair of the index after `git commit <paths>`. Each call that names an
//! index of the tool sets `GIT_INDEX_FILE` to it; else the index is the
//! one of the environment, as git gave it.

use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use super::temp::write_error;
use super::{Git, GitError, failed, succeeded};

impl Git {
    /// The variable of an index of the tool, or none for the index of the
    /// environment.
    pub(crate) fn index_var(index: Option<&Path>) -> Vec<(&'static str, &OsStr)> {
        index
            .map(|index| ("GIT_INDEX_FILE", index.as_os_str()))
            .into_iter()
            .collect()
    }

    /// A call whose exit code is the answer: 0 is true, 1 is false.
    fn yes_or_no(&self, top: &Path, args: &[&str], command: &str) -> Result<bool, GitError> {
        let finished = self.call(top, args, command)?;
        match finished.code {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => Err(failed(command, &finished.stderr)),
        }
    }

    /// The fast path of the hook (11a): the working folder is equal to the
    /// index when `git diff --quiet --no-ext-diff --ignore-submodules`
    /// exits 0 and `git ls-files -z --others --exclude-standard` prints
    /// nothing.
    ///
    /// # Errors
    ///
    /// `Failed` when a call fails.
    pub fn working_equals_index(&self, top: &Path) -> Result<bool, GitError> {
        let args = ["diff", "--quiet", "--no-ext-diff", "--ignore-submodules"];
        if !self.yes_or_no(top, &args, "git diff")? {
            return Ok(false);
        }
        const COMMAND: &str = "git ls-files";
        let args = ["ls-files", "-z", "--others", "--exclude-standard"];
        let finished = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
        Ok(finished.stdout.is_empty())
    }

    /// `git write-tree` on the index: the full hash of its tree.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails (for example an unmerged path).
    pub fn write_tree(&self, top: &Path, index: Option<&Path>) -> Result<String, GitError> {
        const COMMAND: &str = "git write-tree";
        let more = Self::index_var(index);
        let finished = self.call_with(top, &["write-tree"], COMMAND, &more, None)?;
        let finished = succeeded(finished, COMMAND)?;
        Ok(String::from_utf8_lossy(&finished.stdout).trim().to_owned())
    }

    /// The paths of the index at the path or below it (`git
    /// --literal-pathspecs ls-files -z --cached -- <path>`), from the root,
    /// sorted, with no duplicate. A path that is not valid UTF-8 is left
    /// out.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn index_paths(
        &self,
        top: &Path,
        index: Option<&Path>,
        path: &str,
    ) -> Result<Vec<String>, GitError> {
        const COMMAND: &str = "git ls-files";
        let more = Self::index_var(index);
        let args = [
            "--literal-pathspecs",
            "ls-files",
            "-z",
            "--cached",
            "--",
            path,
        ];
        let finished = succeeded(self.call_with(top, &args, COMMAND, &more, None)?, COMMAND)?;
        Ok(nul_paths(&finished.stdout))
    }

    /// True when a path at the path or below it is unmerged
    /// (`git ls-files -u -z -- <path>` prints a path, 10b step 9).
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn has_unmerged(&self, top: &Path, path: &str) -> Result<bool, GitError> {
        const COMMAND: &str = "git ls-files";
        let args = ["--literal-pathspecs", "ls-files", "-u", "-z", "--", path];
        let finished = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
        Ok(!finished.stdout.is_empty())
    }

    /// "The paths that the tool adds" (11a): `git add` of the paths of
    /// `add`, then `git rm --cached` of the paths of `remove`, each with
    /// its paths in a temporary file outside the repository, each path
    /// ending with a NUL byte. The pathspecs are literal: a name of a page
    /// is never a pattern. With no path, there is no call.
    ///
    /// # Errors
    ///
    /// `Failed` when a call fails, `Write` when the temporary file cannot
    /// be written.
    pub fn add_paths(
        &self,
        top: &Path,
        index: Option<&Path>,
        add: &[String],
        remove: &[String],
    ) -> Result<(), GitError> {
        if add.is_empty() && remove.is_empty() {
            return Ok(());
        }
        let folder = self.temp_folder(top)?;
        let more = Self::index_var(index);
        for (paths, command, words) in [
            (add, "git add", &["add"][..]),
            (
                remove,
                "git rm",
                &["rm", "--cached", "-q", "--ignore-unmatch"][..],
            ),
        ] {
            if paths.is_empty() {
                continue;
            }
            let list = folder.path().join("pathspec");
            let mut bytes = Vec::new();
            for path in paths {
                bytes.extend_from_slice(path.as_bytes());
                bytes.push(0);
            }
            fs::write(&list, &bytes).map_err(|error| write_error(&list, &error))?;
            let from = format!("--pathspec-from-file={}", list.display());
            let mut args = vec!["--literal-pathspecs"];
            args.extend(words);
            args.extend([from.as_str(), "--pathspec-file-nul"]);
            succeeded(self.call_with(top, &args, command, &more, None)?, command)?;
        }
        Ok(())
    }

    /// The repair of the index after `git commit <paths>` (11a,
    /// post-commit, step 1): when the path in the working folder is equal
    /// to `HEAD` (a temporary index of `HEAD`: no difference with the
    /// working folder, and no file of the real index that it does not
    /// have, so a new page counts and an untracked file does not), and
    /// the real index is not, `git reset -q HEAD -- <path>`.
    /// True when it repaired the index.
    ///
    /// # Errors
    ///
    /// `Failed` when a call fails, `Write` for the temporary folder.
    pub fn repair_index(&self, top: &Path, path: &str) -> Result<bool, GitError> {
        let staged = ["diff", "--cached", "--quiet", "HEAD", "--", path];
        if self.yes_or_no(top, &staged, "git diff")? {
            return Ok(false);
        }
        let folder = self.temp_folder(top)?;
        let index = folder.path().join("index");
        let more = Self::index_var(Some(&index));
        let read = ["read-tree", "HEAD"];
        succeeded(
            self.call_with(top, &read, "git read-tree", &more, None)?,
            "git read-tree",
        )?;
        const DIFF: &str = "git diff";
        let working = [
            "--literal-pathspecs",
            "diff",
            "--quiet",
            "--no-ext-diff",
            "--",
            path,
        ];
        let finished = self.call_with(top, &working, DIFF, &more, None)?;
        match finished.code {
            Some(0) => {}
            Some(1) => return Ok(false),
            _ => return Err(failed(DIFF, &finished.stderr)),
        }
        const OTHERS: &str = "git ls-files";
        let others = [
            "--literal-pathspecs",
            "ls-files",
            "-z",
            "--others",
            "--exclude-standard",
            "--",
            path,
        ];
        let finished = succeeded(self.call_with(top, &others, OTHERS, &more, None)?, OTHERS)?;
        // Only a path of the real index counts: a file that is in neither
        // `HEAD` nor the real index is untracked, and changes nothing.
        let real = self.index_paths(top, None, path)?;
        if nul_paths(&finished.stdout)
            .iter()
            .any(|other| real.binary_search(other).is_ok())
        {
            return Ok(false);
        }
        const COMMAND: &str = "git reset";
        succeeded(
            self.call(top, &["reset", "-q", "HEAD", "--", path], COMMAND)?,
            COMMAND,
        )?;
        Ok(true)
    }
}

/// The paths of an output of `-z`, sorted, with no duplicate; a path that
/// is not valid UTF-8 is left out.
pub(crate) fn nul_paths(bytes: &[u8]) -> Vec<String> {
    let mut paths: Vec<String> = bytes
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .filter_map(|path| String::from_utf8(path.to_vec()).ok())
        .collect();
    paths.sort();
    paths.dedup();
    paths
}
