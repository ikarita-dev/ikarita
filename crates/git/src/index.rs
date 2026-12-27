//! The calls on an index (11a, 11d): the fast path of the hook, the tree
//! of an index, the paths that the tool adds, the unmerged paths, and the
//! repair of the index after `git commit <paths>`. Each call that names an
//! index of the tool sets `GIT_INDEX_FILE` to it; else the index is the
//! one of the environment, as git gave it.

use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use super::programs::Programs;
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
        let finished = self.call_as(Programs::NoFilter, top, args, command, &[], None)?;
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
        let finished = self.call_as(
            Programs::NoFilter,
            top,
            &["write-tree"],
            COMMAND,
            &more,
            None,
        )?;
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

    /// The paths of the index at the path or below it whose file in the
    /// working folder can differ from the index (`git diff-files`): the ones
    /// that `git add` of the path would add again. A file that is not in the
    /// index is not one of them.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn unstaged_paths(
        &self,
        top: &Path,
        index: Option<&Path>,
        path: &str,
    ) -> Result<Vec<String>, GitError> {
        const COMMAND: &str = "git diff-files";
        let more = Self::index_var(index);
        let args = [
            "--literal-pathspecs",
            "diff-files",
            "--name-only",
            "-z",
            "--no-renames",
            "--no-relative",
            "--no-ext-diff",
            "--",
            path,
        ];
        // The filters of `git add`: git compares the bytes after them.
        let finished = self.call_as(Programs::Kept, top, &args, COMMAND, &more, None)?;
        Ok(nul_paths(&succeeded(finished, COMMAND)?.stdout))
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
        self.add_with(Programs::Kept, top, index, add, &["add"])?;
        self.add_with(
            Programs::Kept,
            top,
            index,
            remove,
            &["rm", "--cached", "-q", "--ignore-unmatch"],
        )
    }

    /// `git <words>` with the paths in a temporary file, literal, on an
    /// index; no call with no path.
    pub(crate) fn add_with(
        &self,
        programs: Programs,
        top: &Path,
        index: Option<&Path>,
        paths: &[String],
        words: &[&str],
    ) -> Result<(), GitError> {
        if paths.is_empty() {
            return Ok(());
        }
        let command = format!("git {}", words.first().unwrap_or(&""));
        let folder = self.temp_folder(top)?;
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
        let more = Self::index_var(index);
        let finished = self.call_as(programs, top, &args, &command, &more, None)?;
        succeeded(finished, &command)?;
        Ok(())
    }

    /// The repair of the index after `git commit <paths>` (11a,
    /// post-commit, step 1; D547), for each path of the folder alone: a
    /// path that differs between the real index and `HEAD`, and whose file
    /// in the working folder is the file of `HEAD` (or is gone in both),
    /// gets the entry of `HEAD`. So a staged file that the commit does not
    /// have stays staged, and it does not stop the repair of the other
    /// paths. A path that starts with `aside` (the description files, which
    /// people stage too) counts only when the commit of `HEAD` changed it.
    /// True when it repaired the index.
    ///
    /// # Errors
    ///
    /// `Failed` when a call fails, `Write` for the temporary folder.
    pub fn repair_index(&self, top: &Path, path: &str, aside: &str) -> Result<bool, GitError> {
        let staged = [
            "diff",
            "--cached",
            "--quiet",
            "--no-ext-diff",
            "HEAD",
            "--",
            path,
        ];
        if self.yes_or_no(top, &staged, "git diff")? {
            return Ok(false);
        }
        const DIFF: &str = "git diff";
        let names = |index: Option<&Path>, words: &[&str]| -> Result<Vec<String>, GitError> {
            // With this setting, a file that differs only by its times in
            // the index is no difference.
            let mut args = vec!["-c", "diff.autoRefreshIndex=true", "--literal-pathspecs"];
            args.extend(words);
            args.extend(["--name-only", "-z", "--no-renames"]);
            args.extend(["--no-relative", "--no-ext-diff", "--no-textconv"]);
            if words.contains(&"--cached") || words.contains(&"diff-tree") {
                args.push("HEAD");
            }
            args.extend(["--", path]);
            let more = Self::index_var(index);
            // The person commits now: a filter gives the real answer.
            let finished = self.call_as(Programs::Kept, top, &args, DIFF, &more, None)?;
            let finished = succeeded(finished, DIFF)?;
            Ok(nul_paths(&finished.stdout))
        };
        let staged = names(None, &["diff", "--cached"])?;
        let folder = self.temp_folder(top)?;
        let index = folder.path().join("index");
        let more = Self::index_var(Some(&index));
        succeeded(
            self.call_as(
                Programs::NoFilter,
                top,
                &["read-tree", "HEAD"],
                "git read-tree",
                &more,
                None,
            )?,
            "git read-tree",
        )?;
        let edited = names(Some(&index), &["diff"])?;
        let head = self.index_paths(top, Some(&index), path)?;
        let of_commit = names(None, &["diff-tree", "-r", "--root", "--no-commit-id"])?;
        let has = |list: &[String], path: &String| list.binary_search(path).is_ok();
        let stale: Vec<String> = staged
            .into_iter()
            .filter(|path| !has(&edited, path))
            .filter(|path| has(&head, path) || fs::symlink_metadata(top.join(path)).is_err())
            .filter(|path| !path.starts_with(aside) || has(&of_commit, path))
            .collect();
        self.add_with(Programs::Kept, top, None, &stale, &["reset", "-q", "HEAD"])?;
        Ok(!stale.is_empty())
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
