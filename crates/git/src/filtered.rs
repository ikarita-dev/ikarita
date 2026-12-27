//! The files under a clean filter (Git LFS, a line-end filter) in a
//! comparison with the working folder (13a, D1079). No filter runs, so git
//! compares the bytes of such a file when its time does not prove that it is
//! the same, and names it as changed. That is each file with the time of the
//! index, for example after a clone. The size, the time and the other values
//! of the file in the index decide for these files.

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::PoisonError;
use std::time::{Duration, SystemTime};

use super::index::nul_paths;
use super::programs::Programs;
use super::reading::copy_index;
use super::temp::write_error;
use super::unwritten::write_list;
use super::{Git, GitError, StatusEntry, succeeded};

impl Git {
    /// Of the paths that git named as changed, those under a filter whose
    /// file is the one of the index.
    pub(crate) fn as_in_index(
        &self,
        top: &Path,
        paths: &[String],
    ) -> Result<BTreeSet<String>, GitError> {
        let mut found = BTreeSet::new();
        if paths.is_empty() || self.named(top)?.filters.is_empty() {
            return Ok(found);
        }
        let folder = self.temp_folder(top)?;
        let filtered = self.under_filter(top, paths, &folder.path().join("paths"))?;
        if !filtered.is_empty() {
            let copy = folder.path().join("index");
            // With a later time of the index, git does not read the file.
            let later = SystemTime::now() + Duration::from_secs(86_400);
            let index = self.index_path(top)?;
            copy_index(&index, &copy, Some(later)).map_err(|error| write_error(&copy, &error))?;
            const COMMAND: &str = "git diff-files";
            let mut args = vec!["diff-files", "-z", "--name-only", "--no-ext-diff"];
            args.push("--ignore-submodules=all");
            let more = [("GIT_INDEX_FILE", copy.as_os_str())];
            let finished = self.call_as(Programs::NoFilter, top, &args, COMMAND, &more, None)?;
            let changed = nul_paths(&succeeded(finished, COMMAND)?.stdout);
            let time = |file: &Path| fs::symlink_metadata(file).and_then(|data| data.modified());
            // Git can compare whole seconds: a file that is newer than the
            // index changed after it.
            let written = time(&index).ok();
            found.extend(filtered);
            found.retain(|path| {
                changed.binary_search(path).is_err()
                    && time(&top.join(path)).map_or(true, |time| Some(time) <= written)
            });
        }
        let mut known = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        known.retain(|path| !paths.contains(path));
        known.extend(found.iter().cloned());
        Ok(found)
    }

    /// Takes the paths out that are not changed: the file is the one of the
    /// index, and the index has the file of `base`.
    pub(crate) fn drop_same(
        &self,
        top: &Path,
        base: &str,
        paths: &[String],
    ) -> Result<BTreeSet<String>, GitError> {
        let mut same = self.as_in_index(top, paths)?;
        if !same.is_empty() {
            const COMMAND: &str = "git diff";
            let mut args = vec!["diff", "--cached", "--name-only", "-z", "--no-renames"];
            args.extend(["--no-relative", "--no-ext-diff", "--no-textconv"]);
            args.extend(["--ignore-submodules", base, "--"]);
            let finished = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
            for path in nul_paths(&finished.stdout) {
                same.remove(&path);
            }
        }
        Ok(same)
    }

    /// The entries of `git status` without the changes of the working folder
    /// that are none.
    pub(crate) fn without_same(
        &self,
        top: &Path,
        mut entries: Vec<StatusEntry>,
    ) -> Result<Vec<StatusEntry>, GitError> {
        let path = |entry: &StatusEntry| String::from_utf8_lossy(&entry.path).into_owned();
        let changed: Vec<String> = entries
            .iter()
            .filter(|entry| entry.worktree == b'M')
            .map(path)
            .collect();
        let same = self.as_in_index(top, &changed)?;
        for entry in &mut entries {
            if entry.worktree == b'M' && same.contains(&path(entry)) {
                entry.worktree = b' ';
            }
        }
        entries.retain(|entry| (entry.index, entry.worktree) != (b' ', b' '));
        Ok(entries)
    }

    /// True when a list of this git said that the file is the one of the
    /// index: its hunks come from the index too.
    pub(crate) fn is_as_in_index(&self, path: &str) -> bool {
        let known = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        known.contains(path)
    }

    /// Those of the paths whose attribute `filter` names a filter of the
    /// configuration.
    fn under_filter(
        &self,
        top: &Path,
        paths: &[String],
        list: &Path,
    ) -> Result<Vec<String>, GitError> {
        const COMMAND: &str = "git check-attr";
        write_list(list, paths.iter().map(String::as_str), 0)?;
        let args = ["check-attr", "-z", "--stdin", "filter"];
        let finished = self.call_with(top, &args, COMMAND, &[], Some(list))?;
        let out = succeeded(finished, COMMAND)?.stdout;
        let names = self.named(top)?.filters;
        // `<path> NUL filter NUL <value> NUL`.
        let fields: Vec<&[u8]> = out.split(|byte| *byte == 0).collect();
        let fields = fields.as_chunks::<3>().0.iter();
        Ok(fields
            .filter(|field| names.iter().any(|name| name == OsStr::from_bytes(field[2])))
            .map(|field| String::from_utf8_lossy(field[0]).into_owned())
            .collect())
    }
}
