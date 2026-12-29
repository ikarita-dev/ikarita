//! The export of a tree (13a, "The export"): the regular files of a
//! commit, or of an index, written to a new temporary folder outside the
//! repository, with each filter of the git configuration turned off, so
//! that no program of the user runs and no network is used (D59). A file
//! whose content the caller does not read is there with no content (D971).
//! The hook (11a) and the change view (13a) both call it.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::gitlinks::links_of;
use super::programs::Programs;
use super::temp::write_error;
use super::unwritten::write_list;
use super::{Git, GitError, TempFolder, succeeded};

/// What the export reads.
#[derive(Clone, Copy, Debug)]
pub enum Source<'a> {
    /// The tree of a commit (`git read-tree <commit>` into a temporary
    /// index).
    Commit(&'a str),
    /// An index file, as an absolute path (the index that git gave a
    /// hook): no `read-tree` (11a).
    Index(&'a Path),
}

/// An exported tree. The temporary folder, with the tree and the index,
/// is deleted when the value is dropped.
#[derive(Debug)]
pub struct Export {
    folder: TempFolder,
    /// The index of the export: `<tmp>/index` for a commit, the given
    /// index for an index.
    pub index: PathBuf,
    /// The root folder of the tree: `<tmp>/tree`.
    pub tree: PathBuf,
    /// The paths of the regular files of the tree, from its root, sorted
    /// in byte order. A path that is not valid UTF-8 is left out, as in the
    /// list of the working folder.
    pub files: Vec<String>,
    /// The path of each submodule of the index, sorted.
    pub submodules: Vec<String>,
    /// The blob of each file that no reader reads.
    blobs: BTreeMap<String, String>,
    /// Those that are not empty in the tree.
    written: BTreeSet<String>,
}

impl Export {
    /// The temporary folder of the export.
    #[must_use]
    pub fn folder(&self) -> &Path {
        self.folder.path()
    }

    /// True when the file is empty in the tree and has a content in git.
    #[must_use]
    pub fn is_unwritten(&self, path: &str) -> bool {
        self.blobs.contains_key(path) && !self.written.contains(path)
    }

    /// The blob of a file that no reader reads.
    #[must_use]
    pub fn blob(&self, path: &str) -> Option<&str> {
        self.blobs.get(path).map(String::as_str)
    }
}

/// The regular files of an index, the blob of each, and the submodules.
type Listed = (Vec<String>, Vec<String>, Vec<String>);

/// The modes of the regular files of an index (13a, step 3).
const REGULAR: [&[u8]; 2] = [b"100644", b"100755"];

impl Git {
    /// Exports the tree of the source, by the steps of 13a. Each call runs
    /// in `top`, the root of the worktree. It sets `GIT_INDEX_FILE` only
    /// to the index of the export, as an absolute path. `unread` says of a
    /// path that no reader of the tree reads its content: the file is in
    /// the tree and is empty, except when git would not write the bytes of
    /// the commit as they are.
    ///
    /// # Errors
    ///
    /// `Failed` when a git call fails (for example a required filter that
    /// is not `lfs`), `Write` when the temporary folder cannot be written.
    pub fn export(
        &self,
        top: &Path,
        source: Source,
        unread: &dyn Fn(&str) -> bool,
    ) -> Result<Export, GitError> {
        let folder = self.temp_folder(top)?;
        let index = match source {
            Source::Commit(commit) => {
                let index = folder.path().join("index");
                self.read_tree(top, &index, commit)
                    .map_err(|error| self.or_partial(top, error))?;
                index
            }
            Source::Index(index) => index.to_path_buf(),
        };
        let (files, all, submodules) = self.regular_files(top, &index)?;
        let tree = folder.path().join("tree");
        fs::create_dir(&tree).map_err(|error| write_error(&tree, &error))?;
        let list = folder.path().join("paths");
        let blobs: BTreeMap<String, String> = files
            .iter()
            .cloned()
            .zip(all)
            .filter(|(path, _)| unread(path))
            .collect();
        let written = self.converted(top, &index, &blobs, &list)?;
        let (empty, full): (Vec<&str>, Vec<&str>) = files
            .iter()
            .map(String::as_str)
            .partition(|path| blobs.contains_key(*path) && !written.contains(*path));
        write_list(&list, full, 0)?;
        self.checkout(top, &index, &tree, &list)
            .map_err(|error| self.or_partial(top, error))?;
        for path in empty {
            make_empty(&tree.join(path))?;
        }
        Ok(Export {
            folder,
            index,
            tree,
            files,
            submodules,
            blobs,
            written,
        })
    }

    /// `GIT_INDEX_FILE=<index> git read-tree <commit>` (step 2).
    fn read_tree(&self, top: &Path, index: &Path, commit: &str) -> Result<(), GitError> {
        const COMMAND: &str = "git read-tree";
        let more = [("GIT_INDEX_FILE", index.as_os_str())];
        let args = ["read-tree", commit];
        let finished = self.call_as(Programs::NoFilter, top, &args, COMMAND, &more, None)?;
        succeeded(finished, COMMAND)?;
        Ok(())
    }

    /// The paths of the entries of stage 0 whose mode is a regular file:
    /// `git ls-files -z --stage` on the index (step 3). A symbolic link and
    /// a submodule are not exported, nor a path outside of the repository. With
    /// the blob of each, and the paths of the submodules.
    fn regular_files(&self, top: &Path, index: &Path) -> Result<Listed, GitError> {
        const COMMAND: &str = "git ls-files";
        let more = [("GIT_INDEX_FILE", index.as_os_str())];
        let args = ["ls-files", "-z", "--stage"];
        let finished = succeeded(self.call_with(top, &args, COMMAND, &more, None)?, COMMAND)?;
        let mut files: Vec<(String, String)> = finished
            .stdout
            .split(|byte| *byte == 0)
            .filter_map(|entry| {
                // `<mode> <object> <stage>\t<path>`.
                let tab = entry.iter().position(|byte| *byte == b'\t')?;
                let mut fields = entry[..tab].split(|byte| *byte == b' ');
                let mode = fields.next()?;
                let blob = fields.next()?;
                let stage = fields.next()?;
                let path = &entry[tab + 1..];
                let regular = REGULAR.contains(&mode) && stage == b"0" && is_inside(path);
                let path = || String::from_utf8(path.to_vec()).ok();
                let path = regular.then(path)??;
                Some((path, String::from_utf8_lossy(blob).into_owned()))
            })
            .collect();
        files.sort();
        files.dedup();
        let (files, blobs) = files.into_iter().unzip();
        Ok((files, blobs, links_of(&finished.stdout)))
    }

    /// `git <off> checkout-index -z --stdin --prefix=<tree>/` with the
    /// paths of the list on standard input, each filter turned off, and
    /// `GIT_LFS_SKIP_SMUDGE=1` (step 5).
    fn checkout(&self, top: &Path, index: &Path, tree: &Path, list: &Path) -> Result<(), GitError> {
        const COMMAND: &str = "git checkout-index";
        let prefix = format!("--prefix={}/", tree.display());
        let args = ["checkout-index", "-z", "--stdin", prefix.as_str()];
        let more = [
            ("GIT_INDEX_FILE", index.as_os_str()),
            ("GIT_LFS_SKIP_SMUDGE", OsStr::new("1")),
        ];
        let finished = self.call_as(Programs::NoSmudge, top, &args, COMMAND, &more, Some(list))?;
        succeeded(finished, COMMAND)?;
        Ok(())
    }
}

/// True for a path inside the repository: each name is not empty, not `.` and
/// not `..`. Git never writes another path in an index, but an index that
/// somebody else made can have one, and git gives it as it is. A nested
/// repository has one `/` at its end.
pub(crate) fn is_inside(path: &[u8]) -> bool {
    path.strip_suffix(b"/")
        .unwrap_or(path)
        .split(|byte| *byte == b'/')
        .all(|name| !matches!(name, b"" | b"." | b".."))
}

/// Makes an empty file in the exported tree. A disk that ignores the letter
/// case can have it already, from another path.
fn make_empty(path: &Path) -> Result<(), GitError> {
    let failed = |error: std::io::Error| write_error(path, &error);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(failed)?;
    }
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Err(error) if error.kind() != ErrorKind::AlreadyExists => Err(failed(error)),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::is_inside;

    #[test]
    fn a_path_inside_the_repository() {
        for path in ["a", "a/b.rs", "a/nested/", "..a/b..", ".hidden/x", "a\\b"] {
            assert!(is_inside(path.as_bytes()), "{path}");
        }
        for path in [
            "", "/", "/a", "../a", "a/../b", "a/..", "./a", "a//b", "a//",
        ] {
            assert!(!is_inside(path.as_bytes()), "{path}");
        }
    }
}
