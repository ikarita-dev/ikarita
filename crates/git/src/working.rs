//! The blob of a file of the working folder, to compare it with the one of a
//! commit without a read of the file (07a, D971).

use std::collections::BTreeMap;
use std::path::Path;

use super::unwritten::{Blob, ReadFile, no_answer, write_list};
use super::{Git, GitError, succeeded};

/// The most bytes of the pointer file of Git LFS (07a).
const POINTER: u64 = 1024;

/// The blobs of some files of the working folder.
#[derive(Debug, Default)]
pub struct WorkingBlobs {
    /// The blob of the bytes of each file, or the blob of the index when git
    /// says that the file did not change after it.
    pub blobs: BTreeMap<String, String>,
    /// For a file that git does not say that about: its blob in the index.
    pub before: BTreeMap<String, String>,
}

impl Git {
    /// The blob id of each file of the working folder: from the index when
    /// the file did not change after it, else from the bytes (`git
    /// hash-object --no-filters`; nothing is written).
    ///
    /// # Errors
    ///
    /// `Failed` when a call fails, `Write` for the temporary file.
    pub fn working_blobs(&self, top: &Path, paths: &[&str]) -> Result<WorkingBlobs, GitError> {
        let mut found = WorkingBlobs::default();
        if paths.is_empty() {
            return Ok(found);
        }
        let mut index = self.index_blobs(top)?;
        let mut listed: Vec<&str> = Vec::new();
        for path in paths {
            match index.remove(*path) {
                Some((blob, true)) => {
                    found.blobs.insert((*path).to_owned(), blob);
                    continue;
                }
                Some((blob, false)) => {
                    found.before.insert((*path).to_owned(), blob);
                }
                None => {}
            }
            listed.push(path);
        }
        // A list has one path on each line: a path with a line end goes as
        // an argument.
        let (alone, listed): (Vec<&str>, Vec<&str>) =
            listed.into_iter().partition(|path| path.contains('\n'));
        if !listed.is_empty() {
            let folder = self.temp_folder(top)?;
            let list = folder.path().join("paths");
            // `./`: git reads a path that starts with a quote as an escaped one.
            let lines: Vec<String> = listed.iter().map(|path| format!("./{path}")).collect();
            write_list(&list, lines.iter().map(String::as_str), b'\n')?;
            self.hash_objects(top, &["--stdin-paths"], Some(&list), &listed, &mut found)?;
        }
        for path in alone {
            self.hash_objects(top, &["--", path], None, &[path], &mut found)?;
        }
        Ok(found)
    }

    fn hash_objects(
        &self,
        top: &Path,
        more: &[&str],
        list: Option<&Path>,
        paths: &[&str],
        found: &mut WorkingBlobs,
    ) -> Result<(), GitError> {
        const COMMAND: &str = "git hash-object";
        let mut args = vec!["hash-object", "--no-filters"];
        args.extend(more);
        let finished = succeeded(self.call_with(top, &args, COMMAND, &[], list)?, COMMAND)?;
        let text = String::from_utf8_lossy(&finished.stdout);
        let ids: Vec<&str> = text.lines().collect();
        if ids.len() != paths.len() {
            return Err(no_answer(COMMAND));
        }
        let ids = ids.into_iter().map(str::to_owned);
        let paths = paths.iter().map(|path| (*path).to_owned());
        found.blobs.extend(paths.zip(ids));
        Ok(())
    }

    /// Gives the content of each blob that is small enough for a pointer
    /// file of Git LFS, by the path of its file.
    ///
    /// # Errors
    ///
    /// As `Git::read_unwritten`.
    pub fn read_small(
        &self,
        top: &Path,
        blobs: &BTreeMap<String, String>,
        read: &mut ReadFile<'_>,
    ) -> Result<(), GitError> {
        if blobs.is_empty() {
            return Ok(());
        }
        let folder = self.temp_folder(top)?;
        let blobs: Vec<Blob> = blobs
            .iter()
            .map(|(path, blob)| (path.as_str(), blob.as_str()))
            .collect();
        let sizes = self.sizes(top, folder.path(), &blobs)?;
        let small: Vec<(Blob, u64)> = blobs
            .into_iter()
            .zip(sizes)
            .filter(|(_, size)| *size <= POINTER)
            .collect();
        self.read_answer(top, folder.path(), &small, read)
    }

    /// The blob of each file of the index, and true when git says that the
    /// file of the working folder is the same. A file that the person told
    /// git not to look at (`assume-unchanged`, `skip-worktree`) is not.
    fn index_blobs(&self, top: &Path) -> Result<BTreeMap<String, (String, bool)>, GitError> {
        const FILES: &str = "git ls-files";
        const CHANGED: &str = "git diff-files";
        let args = ["ls-files", "-z", "-v", "--stage"];
        let files = succeeded(self.call(top, &args, FILES)?, FILES)?.stdout;
        // For a file with the time of the index, git compares the content
        // through the clean filter. No program of the person runs (D59).
        let mut off: Vec<String> = Vec::new();
        for name in self.filters(top)? {
            for key in ["clean=", "process=", "required=false"] {
                off.extend(["-c".to_owned(), format!("filter.{name}.{key}")]);
            }
        }
        let mut args: Vec<&str> = off.iter().map(String::as_str).collect();
        args.extend([
            "diff-files",
            "-z",
            "--name-only",
            "--no-ext-diff",
            "--ignore-submodules=all",
        ]);
        let changed = succeeded(self.call(top, &args, CHANGED)?, CHANGED)?.stdout;
        let changed: std::collections::HashSet<&[u8]> = changed.split(|byte| *byte == 0).collect();
        Ok(files
            .split(|byte| *byte == 0)
            .filter_map(|entry| {
                // `<tag> <mode> <object> <stage>\t<path>`.
                let tab = entry.iter().position(|byte| *byte == b'\t')?;
                let (head, path) = (&entry[..tab], &entry[tab + 1..]);
                let head = std::str::from_utf8(head).ok()?;
                let mut fields = head.split(' ');
                let (tag, _, blob) = (fields.next()?, fields.next()?, fields.next()?);
                let staged = fields.next()? == "0";
                let path = staged.then(|| std::str::from_utf8(path).ok())??;
                let same = tag == "H" && !changed.contains(path.as_bytes());
                Some((path.to_owned(), (blob.to_owned(), same)))
            })
            .collect())
    }
}
