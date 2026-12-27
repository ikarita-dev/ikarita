//! The repository of a command (10a, "The repository"; 03a): git and its
//! version, the root of the working folder, and the list of its files.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use ikarita_git::{Git, OLDEST};
use ikarita_model::{NAME, Tree};

use crate::errors::ErrorMessage;
use crate::messages::{git_too_old, not_a_repository, of_git};

/// The working folder of a git repository.
pub struct Repository {
    git: Git,
    /// The root: `git rev-parse --show-toplevel`.
    pub root: PathBuf,
    /// Each path of the working folder that git gives (the tracked files
    /// and the files that git does not track and does not ignore), from
    /// the root, sorted in byte order. A path that is not valid UTF-8 is
    /// left out: no reader and no page can use it.
    pub paths: Vec<String>,
}

impl Repository {
    /// Checks git and its version, and finds the repository of the folder.
    ///
    /// # Errors
    ///
    /// `git-missing`, `git-too-old`, `not-a-repository` or `git-failed`.
    pub fn open(folder: &Path, env: &[(OsString, OsString)]) -> Result<Repository, ErrorMessage> {
        let git = Git::find(env, folder)
            .map_err(|error| of_git(&error))?
            .with_name(NAME);
        // A current folder that was deleted is in no working folder.
        if !folder.is_dir() {
            return Err(not_a_repository());
        }
        if let Some(version) = git.version(folder).map_err(|error| of_git(&error))?
            && version < OLDEST
        {
            return Err(git_too_old(version));
        }
        let root = git
            .toplevel(folder)
            .map_err(|error| of_git(&error))?
            .ok_or_else(not_a_repository)?;
        let paths = git
            .working_paths(&root)
            .map_err(|error| of_git(&error))?
            .into_iter()
            .filter_map(|path| String::from_utf8(path).ok())
            .collect();
        Ok(Repository { git, root, paths })
    }

    /// Git, with the environment of the command.
    #[must_use]
    pub fn git(&self) -> &Git {
        &self.git
    }

    /// The paths (from the root) that git ignores, of the list.
    ///
    /// # Errors
    ///
    /// `git-failed`.
    pub fn ignored(&self, paths: &[String]) -> Result<Vec<String>, ErrorMessage> {
        self.git
            .ignored(&self.root, paths)
            .map_err(|error| of_git(&error))
    }

    /// The gitlinks of the index (submodules, also those that are not
    /// checked out) at `docs` or below it, in any letter case, from the
    /// root, sorted (09a, the safety rule, step 1).
    ///
    /// # Errors
    ///
    /// `git-failed`.
    pub fn gitlinks_in_docs(&self) -> Result<Vec<String>, ErrorMessage> {
        self.git
            .gitlinks(&self.root, "docs")
            .map_err(|error| of_git(&error))
    }

    /// The tree of the working folder (03a): the paths that are regular
    /// files on the disk. A tracked file that is deleted, a symbolic link,
    /// a submodule and a folder are not in it, and no file below a folder
    /// that is a symbolic link now: it can be outside the repository.
    #[must_use]
    pub fn tree(&self) -> Tree {
        let kind = |path: &str| fs::symlink_metadata(self.root.join(path));
        let mut folders: HashMap<&str, bool> = HashMap::new();
        let files = self
            .paths
            .iter()
            .filter(|path| {
                kind(path).is_ok_and(|meta| meta.is_file())
                    && path.match_indices('/').all(|(at, _)| {
                        let folder = &path[..at];
                        *folders.entry(folder).or_insert_with(|| {
                            kind(folder).is_ok_and(|meta| meta.file_type().is_dir())
                        })
                    })
            })
            .cloned()
            .collect();
        Tree {
            root: self.root.clone(),
            files,
        }
    }
}
