//! The folder of the hooks that git uses, for the command `hooks` (11b,
//! "The command hooks", D188 to D190). With no `core.hooksPath` it is the
//! folder of the clone, which the installation writes. A folder of
//! `core.hooksPath` outside the worktree (for example `~/.githooks`,
//! which all the repositories of a person use) gets the shared script of
//! the tool, only when a person runs `hooks`: a hook that was there is
//! kept as in the folder of the clone (see `kept`). A folder inside the
//! worktree, also one that is a link to another place, and the folder of
//! husky, get no write (D121, D1094).

use std::fs;
use std::path::{Component, Path, PathBuf};

use ikarita_git::GitError;

pub use super::install::shown_path;
use super::install::{Target, take_lock, write_hooks};
use super::plan::program;
use super::script::shared_script;
use crate::commands::SetupAction;
use crate::messages::{hooks_not_installed, system_message};
use crate::output::Output;
use crate::repository::Repository;

/// The folder of the hooks that git uses in the repository.
pub enum HooksFolder {
    /// No `core.hooksPath`: the folder of the clone.
    Clone(PathBuf),
    /// The folder of `core.hooksPath`, outside the worktree.
    Shared(PathBuf),
    /// The folder of `core.hooksPath` inside the worktree, or of husky: a
    /// person adds the line to the hooks of the repository.
    Repository(PathBuf),
}

impl HooksFolder {
    /// The absolute path of the folder.
    #[must_use]
    pub fn path(&self) -> &Path {
        match self {
            HooksFolder::Clone(path)
            | HooksFolder::Shared(path)
            | HooksFolder::Repository(path) => path,
        }
    }
}

/// The folder of the hooks that git uses (`git rev-parse --git-path
/// hooks`, which follows `core.hooksPath` of any scope), and its kind.
///
/// # Errors
///
/// The error of git.
pub fn hooks_folder(repository: &Repository) -> Result<HooksFolder, GitError> {
    let git = repository.git();
    let root = &repository.root;
    let folder = git.git_path(root, "hooks")?;
    let Some(value) = git.config_get(root, "core.hooksPath", false)? else {
        return Ok(HooksFolder::Clone(folder));
    };
    let value = value.trim_end_matches('/');
    let husky = value.ends_with(".husky/_") || value.ends_with(".husky");
    if husky || is_of_repository(repository, &folder)? {
        Ok(HooksFolder::Repository(folder))
    } else {
        Ok(HooksFolder::Shared(folder))
    }
}

/// True when the folder of the hooks is one of the repository: inside the
/// worktree or the main worktree, as `core.hooksPath` names it or after the
/// symbolic links. A clone can bring a link at a folder of the first kind, so
/// one of the two is enough.
///
/// # Errors
///
/// The error of git.
pub fn is_of_repository(repository: &Repository, folder: &Path) -> Result<bool, GitError> {
    let root = &repository.root;
    let git = repository.git();
    let named = git.config_path(root, "core.hooksPath")?;
    let common = git.common_dir(root)?;
    let common = fs::canonicalize(&common).unwrap_or(common);
    let main = common
        .parent()
        .filter(|_| common.file_name().is_some_and(|name| name == ".git"));
    let worktrees = [Some(root.as_path()), main];
    Ok(worktrees.into_iter().flatten().any(|top| {
        inside(top, folder)
            || named
                .as_ref()
                // A path that is not absolute starts at the worktree.
                .is_some_and(|named| inside_as_named(top, &root.join(named)))
    }))
}

/// True when the folder is inside the worktree, after symbolic links (a
/// folder that does not exist yet is compared as git gives it).
fn inside(top: &Path, folder: &Path) -> bool {
    let real = |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    real(folder).starts_with(real(top))
}

/// True when the path goes into the worktree and does not leave it with `..`.
/// The folder of the worktree is found by its identity, so another case of the
/// letters or a link above it changes nothing.
fn inside_as_named(top: &Path, path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let identity = |path: &Path| fs::metadata(path).ok().map(|meta| (meta.dev(), meta.ino()));
    let Some(wanted) = identity(top) else {
        return true;
    };
    let mut at = PathBuf::new();
    // The folders below the worktree; `None` outside of it.
    let mut below: Option<usize> = None;
    for piece in path.components() {
        at.push(piece);
        below = match piece {
            Component::ParentDir => below.and_then(|below| below.checked_sub(1)),
            Component::CurDir => below,
            _ => below.map(|below| below + 1),
        };
        if identity(&at) == Some(wanted) {
            below = Some(0);
        }
    }
    below.is_some()
}

/// The folder for a line of text: from the root when it is inside the
/// worktree, `~/…` when it is inside the home folder, else absolute.
#[must_use]
pub fn shown_folder(root: &Path, folder: &Path, home: Option<&Path>) -> String {
    if folder.starts_with(root) {
        return shown_path(root, folder);
    }
    match home.and_then(|home| folder.strip_prefix(home).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_owned(),
        Some(rest) => format!("~/{}", rest.to_string_lossy()),
        None => folder.to_string_lossy().into_owned(),
    }
}

/// Writes the shared script of each event into the shared folder (step 3
/// of the installation, under its lock, with the shared script), and
/// makes the folder when it does not exist. Gives the actions of the
/// setup; prints their lines and the warning `hooks-not-installed`.
pub fn install_shared(
    repository: &Repository,
    output: &mut Output,
    folder: &Path,
) -> Vec<SetupAction> {
    let mut actions = Vec::new();
    let Some(_lock) = take_lock(repository, output) else {
        return actions;
    };
    let shown = folder.to_string_lossy().into_owned();
    if let Err(error) = fs::create_dir_all(folder) {
        output.warning(hooks_not_installed(&shown, &system_message(&error)));
        return actions;
    }
    if !folder.is_dir() {
        output.warning(hooks_not_installed(&shown, "it is not a folder"));
        return actions;
    }
    let program = program();
    let to = Target {
        folder,
        program: &program,
        text_of: shared_script,
    };
    write_hooks(repository, output, false, &to, &mut actions);
    actions
}

#[cfg(test)]
mod tests {
    use super::{inside_as_named, shown_folder};
    use std::fs;
    use std::os::unix::fs::symlink;
    use std::path::Path;

    /// The folder of the worktree is the same one with another spelling.
    #[test]
    fn a_folder_of_the_worktree_as_its_name_says() {
        let name = format!("named-{}", std::process::id());
        let base = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&base);
        for folder in ["real/Shop/sub", "outside/hooks"] {
            fs::create_dir_all(base.join(folder)).expect("a folder");
        }
        symlink(base.join("outside/hooks"), base.join("real/Shop/link")).expect("a link");
        symlink(base.join("real"), base.join("other-name")).expect("a link");
        let top = base.join("real/Shop");
        let is = |path: &str| inside_as_named(&top, &base.join(path));
        for path in [
            "real/Shop/link",
            "real/Shop/not-there",
            "real/Shop/sub/../link",
            "real/../real/Shop/link",
            "other-name/Shop/link",
            "real/Shop",
        ] {
            assert!(is(path), "{path}");
        }
        for path in [
            "outside/hooks",
            "real/Shop/../../outside/hooks",
            "real/Shop/sub/../../hooks",
            "real/Shopping",
        ] {
            assert!(!is(path), "{path}");
        }
        // Where the file system has no case of letters.
        assert_eq!(is("real/shop/link"), base.join("real/shop").exists());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn the_folder_in_a_line() {
        let root = Path::new("/work/repo");
        let home = Some(Path::new("/home/dev"));
        let shown = |folder: &str| shown_folder(root, Path::new(folder), home);
        assert_eq!(shown("/work/repo/.githooks"), ".githooks");
        assert_eq!(shown("/home/dev/.githooks"), "~/.githooks");
        assert_eq!(shown("/home/dev"), "~");
        assert_eq!(shown("/home/developer/hooks"), "/home/developer/hooks");
        assert_eq!(shown("/etc/git/hooks"), "/etc/git/hooks");
    }
}
