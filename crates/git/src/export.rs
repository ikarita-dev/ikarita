//! The export of a tree (13a, "The export"): the regular files of a
//! commit, or of an index, written to a new temporary folder outside the
//! repository, with each filter of the git configuration turned off, so
//! that no program of the user runs and no network is used (D59). The
//! hook (11a) and the change view (13a) both call it.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use super::temp::write_error;
use super::{Git, GitError, TempFolder, failed, succeeded};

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
}

impl Export {
    /// The temporary folder of the export.
    #[must_use]
    pub fn folder(&self) -> &Path {
        self.folder.path()
    }
}

/// The modes of the regular files of an index (13a, step 3).
const REGULAR: [&[u8]; 2] = [b"100644", b"100755"];

impl Git {
    /// Exports the tree of the source, by the steps of 13a. Each call runs
    /// in `top`, the root of the worktree. It sets `GIT_INDEX_FILE` only
    /// to the index of the export, as an absolute path.
    ///
    /// # Errors
    ///
    /// `Failed` when a git call fails (for example a required filter that
    /// is not `lfs`), `Write` when the temporary folder cannot be written.
    pub fn export(&self, top: &Path, source: Source) -> Result<Export, GitError> {
        let folder = self.temp_folder(top)?;
        let index = match source {
            Source::Commit(commit) => {
                let index = folder.path().join("index");
                self.read_tree(top, &index, commit)?;
                index
            }
            Source::Index(index) => index.to_path_buf(),
        };
        let files = self.regular_files(top, &index)?;
        let tree = folder.path().join("tree");
        fs::create_dir(&tree).map_err(|error| write_error(&tree, &error))?;
        let list = folder.path().join("paths");
        let mut bytes = Vec::new();
        for path in &files {
            bytes.extend_from_slice(path.as_bytes());
            bytes.push(0);
        }
        fs::write(&list, &bytes).map_err(|error| write_error(&list, &error))?;
        self.checkout(top, &index, &tree, &list)?;
        Ok(Export {
            folder,
            index,
            tree,
            files,
        })
    }

    /// `GIT_INDEX_FILE=<index> git read-tree <commit>` (step 2).
    fn read_tree(&self, top: &Path, index: &Path, commit: &str) -> Result<(), GitError> {
        const COMMAND: &str = "git read-tree";
        let more = [("GIT_INDEX_FILE", index.as_os_str())];
        let args = ["read-tree", commit];
        succeeded(self.call_with(top, &args, COMMAND, &more, None)?, COMMAND)?;
        Ok(())
    }

    /// The paths of the entries of stage 0 whose mode is a regular file:
    /// `git ls-files -z --stage` on the index (step 3). A symbolic link and
    /// a submodule are not exported.
    fn regular_files(&self, top: &Path, index: &Path) -> Result<Vec<String>, GitError> {
        const COMMAND: &str = "git ls-files";
        let more = [("GIT_INDEX_FILE", index.as_os_str())];
        let args = ["ls-files", "-z", "--stage"];
        let finished = succeeded(self.call_with(top, &args, COMMAND, &more, None)?, COMMAND)?;
        let mut files: Vec<String> = finished
            .stdout
            .split(|byte| *byte == 0)
            .filter_map(|entry| {
                // `<mode> <object> <stage>\t<path>`.
                let tab = entry.iter().position(|byte| *byte == b'\t')?;
                let mut fields = entry[..tab].split(|byte| *byte == b' ');
                let mode = fields.next()?;
                let stage = fields.nth(1)?;
                let regular = REGULAR.contains(&mode) && stage == b"0";
                regular.then(|| String::from_utf8(entry[tab + 1..].to_vec()).ok())?
            })
            .collect();
        files.sort();
        files.dedup();
        Ok(files)
    }

    /// The names of the filters of the git configuration (step 4): the
    /// text between `filter.` and the last `.` of each key.
    fn filters(&self, top: &Path) -> Result<Vec<String>, GitError> {
        const COMMAND: &str = "git config";
        let args = [
            "config",
            "-z",
            "--name-only",
            "--get-regexp",
            r"^filter\..+\.(clean|smudge|process|required)$",
        ];
        let finished = self.call(top, &args, COMMAND)?;
        // Exit 1: no key matches.
        match finished.code {
            Some(0) => {}
            Some(1) if finished.stderr.is_empty() => return Ok(Vec::new()),
            _ => return Err(failed(COMMAND, &finished.stderr)),
        }
        let mut names: Vec<String> = finished
            .stdout
            .split(|byte| *byte == 0)
            .filter_map(|key| {
                let key = String::from_utf8_lossy(key);
                let rest = key.strip_prefix("filter.")?;
                let (name, _) = rest.rsplit_once('.')?;
                Some(name.to_owned())
            })
            .collect();
        names.sort();
        names.dedup();
        Ok(names)
    }

    /// `git <off> checkout-index -z --stdin --prefix=<tree>/` with the
    /// paths of the list on standard input, each filter turned off, and
    /// `GIT_LFS_SKIP_SMUDGE=1` (step 5).
    fn checkout(&self, top: &Path, index: &Path, tree: &Path, list: &Path) -> Result<(), GitError> {
        const COMMAND: &str = "git checkout-index";
        let mut off: Vec<String> = Vec::new();
        for name in self.filters(top)? {
            off.push("-c".to_owned());
            off.push(format!("filter.{name}.smudge="));
            off.push("-c".to_owned());
            off.push(format!("filter.{name}.process="));
            if name == "lfs" {
                off.push("-c".to_owned());
                off.push(format!("filter.{name}.required=false"));
            }
        }
        let prefix = format!("--prefix={}/", tree.display());
        let mut args: Vec<&str> = off.iter().map(String::as_str).collect();
        args.extend(["checkout-index", "-z", "--stdin", prefix.as_str()]);
        let more = [
            ("GIT_INDEX_FILE", index.as_os_str()),
            ("GIT_LFS_SKIP_SMUDGE", OsStr::new("1")),
        ];
        let finished = self.call_with(top, &args, COMMAND, &more, Some(list))?;
        succeeded(finished, COMMAND)?;
        Ok(())
    }
}
