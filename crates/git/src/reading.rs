//! The calls that only read keep the index of the person (13a). `git diff`
//! writes the index when a file has a new time and the same content, in each
//! version of git and also with `GIT_OPTIONAL_LOCKS=0`; it then holds
//! `index.lock`, and a `git add` of the person at that moment fails. With
//! `diff.autoRefreshIndex=false` it writes nothing, but it names such a file
//! as changed. So the call reads a copy of the index.

use std::ffi::OsStr;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::programs::Programs;
use super::temp::write_error;
use super::{Finished, Git, GitError, succeeded};

/// The variable that stops the write of the index in `git status`.
pub(crate) const NO_LOCKS: (&str, &str) = ("GIT_OPTIONAL_LOCKS", "0");

/// Copies the index with its time, or with the one of the caller: git compares the time of a file with the
/// time of the index to find a change in the same second. The open file is
/// one version of the index, also when git replaces it now. With no index
/// (no file was added yet) there is no copy: git reads both the same.
pub(crate) fn copy_index(from: &Path, to: &Path, time: Option<SystemTime>) -> io::Result<()> {
    let mut index = match File::open(from) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        index => index?,
    };
    let time = match time {
        Some(time) => time,
        None => index.metadata()?.modified()?,
    };
    let mut copy = File::create(to)?;
    io::copy(&mut index, &mut copy)?;
    copy.set_modified(time)
}

impl Git {
    /// The index that a call in `top` reads: `GIT_INDEX_FILE` in a hook, else
    /// the one of the worktree. Git says it one time for each `Git`.
    pub(crate) fn index_path(&self, top: &Path) -> Result<PathBuf, GitError> {
        if let Some((_, index)) = self.index.get().filter(|(of, _)| of == top) {
            return Ok(index.clone());
        }
        let index = self.git_path(top, "index")?;
        let _ = self.index.set((top.to_owned(), index.clone()));
        Ok(index)
    }

    /// A `git diff` with the working folder: the same answer, and the index
    /// of the person stays as it is.
    pub(crate) fn diff_working(
        &self,
        top: &Path,
        args: &[&str],
        more: &[(&str, &OsStr)],
    ) -> Result<Finished, GitError> {
        let index = self.index_path(top)?;
        let folder = self.temp_folder(top)?;
        let copy = folder.path().join("index");
        copy_index(&index, &copy, None).map_err(|error| write_error(&copy, &error))?;
        let mut all = vec![("GIT_INDEX_FILE", copy.as_os_str())];
        all.extend(more);
        self.call_as(Programs::NoFilter, top, args, "git diff", &all, None)
    }

    /// Makes `copy` an index of `HEAD`. It is a copy of the index of the
    /// person first, so each file that is the same there keeps its time, and
    /// git does not read it.
    pub(crate) fn head_index(&self, top: &Path, copy: &Path) -> Result<(), GitError> {
        const COMMAND: &str = "git read-tree";
        copy_index(&self.index_path(top)?, copy, None)
            .map_err(|error| write_error(copy, &error))?;
        let more = Self::index_var(Some(copy));
        let args = ["read-tree", "--reset", "HEAD"];
        succeeded(
            self.call_as(Programs::NoFilter, top, &args, COMMAND, &more, None)?,
            COMMAND,
        )?;
        Ok(())
    }
}
