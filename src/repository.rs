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

/// The files where a framework keeps its routes and its tables (39d).
const WITH_ROUTES_OR_TABLES: [&str; 14] = [
    "**/routes/*.php",
    "**/config/routes.php",
    "**/config/routes.rb",
    "**/config/routes/*.rb",
    "**/db/schema.rb",
    "**/db/structure.sql",
    "**/schema.prisma",
    "**/urls.py",
    "**/app/**/route.ts",
    "**/app/**/route.js",
    "**/app/**/page.tsx",
    "**/app/**/page.jsx",
    "**/app/**/page.ts",
    "**/app/**/page.js",
];

/// True for a folder that is never the code of the person.
fn is_of_others(name: &str) -> bool {
    name.starts_with('.') || ["node_modules", "vendor", "target", "testdata"].contains(&name)
}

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

    /// The question for the files with routes or tables that git ignores. It
    /// has its own copies, so that another thread can ask it.
    pub fn hidden_files(&self) -> impl Fn() -> Vec<String> + Send + 'static {
        let (git, root) = (self.git.clone(), self.root.clone());
        move || {
            let found = git.ignored_files(&root, &WITH_ROUTES_OR_TABLES);
            let mut found = found.unwrap_or_default();
            found.retain(|path| !path.split('/').any(is_of_others));
            found
        }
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
            submodules: self.submodules(),
        }
    }

    /// The submodules of the index (39d). Git runs only when a path of the
    /// list is no file and no link: a submodule is a folder, or nothing when
    /// it was deleted. Without an answer of git there is none.
    fn submodules(&self) -> Vec<String> {
        let mut paths = self.paths.iter().filter(|path| !path.ends_with('/'));
        let is_folder_or_absent = |path: &String| {
            fs::symlink_metadata(self.root.join(path)).map_or(true, |meta| meta.is_dir())
        };
        if !paths.any(is_folder_or_absent) {
            return Vec::new();
        }
        self.git.submodules(&self.root).unwrap_or_default()
    }
}
