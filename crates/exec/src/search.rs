//! The folders where the tool looks for a program (03e, 11b, D1082): the
//! absolute folders of the `PATH` that are not in the repository. A file of
//! the repository never runs as `git`, `go` or the program of the browser,
//! also when `npm run` puts `<repository>/node_modules/.bin` in the `PATH`.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use crate::call::find_program;

/// The file or folder of git at the top of a working folder.
const GIT: &str = ".git";

/// The path of the main working folder comes before it in the `.git` file of
/// a linked worktree.
const OF_WORKTREE: &[u8] = b"/.git/worktrees/";

/// The largest `.git` file that the search reads.
const LIMIT: u64 = 1 << 16;

/// A folder, with no question of how a path writes it: a link, another case
/// on macOS, or a second mount give the same one.
type Identity = (u64, u64);

fn identity(folder: &Path) -> Option<Identity> {
    let meta = fs::metadata(folder).ok()?;
    Some((meta.dev(), meta.ino()))
}

/// The absolute folders of a `PATH`, in their order.
pub(crate) fn absolute_folders(path: &OsStr) -> Vec<PathBuf> {
    std::env::split_paths(path)
        .filter(|folder| folder.is_absolute())
        .collect()
}

/// The `PATH` with only its absolute folders that exist and are not in the
/// repository of `folder`: not the top of its working folder, no folder
/// below it and, in a linked worktree, none of the main working folder.
#[must_use]
pub fn search_path(path: &OsStr, folder: &Path) -> OsString {
    let tops = tops(folder);
    let folders = absolute_folders(path)
        .into_iter()
        .filter(|folder| fs::canonicalize(folder).is_ok_and(|real| !is_in(&real, &tops)));
    // The folders come from a `PATH`, so they can be joined again.
    std::env::join_paths(folders).unwrap_or_default()
}

fn is_in(real: &Path, tops: &[Identity]) -> bool {
    // A folder above that cannot be read: nobody knows where it is.
    real.ancestors()
        .any(|folder| identity(folder).is_none_or(|folder| tops.contains(&folder)))
}

/// True when the program is in the `PATH`, but only in folders that
/// `search_path` leaves out: a person sees it there, and the tool does not run
/// it.
#[must_use]
pub fn is_left_out(name: &str, path: &OsStr, folder: &Path) -> bool {
    find_program(name, Some(path)).is_some()
        && find_program(name, Some(&search_path(path, folder))).is_none()
}

/// The top of the working folder of `folder`, and of the main one.
fn tops(folder: &Path) -> Vec<Identity> {
    let Ok(real) = fs::canonicalize(folder) else {
        return Vec::new();
    };
    let is_top = |folder: &&Path| fs::symlink_metadata(folder.join(GIT)).is_ok();
    let Some(top) = real.ancestors().find(is_top) else {
        return Vec::new();
    };
    let main = main_folder(top);
    [Some(top), main.as_deref()]
        .into_iter()
        .flatten()
        .filter_map(identity)
        .collect()
}

/// The main working folder of a linked worktree: its file `.git` is
/// `gitdir: <main>/.git/worktrees/<name>`.
fn main_folder(top: &Path) -> Option<PathBuf> {
    let text = crate::read_regular(&top.join(GIT), LIMIT).ok()??;
    let path = text.strip_prefix(b"gitdir: ")?;
    let end = path
        .windows(OF_WORKTREE.len())
        .position(|part| part == OF_WORKTREE)?;
    Some(top.join(OsString::from_vec(path[..end].to_vec())))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::{is_left_out, search_path};
    use crate::support::{TempDir, write_program};

    fn left(folders: &[String], from: &Path) -> Vec<String> {
        let left = search_path(folders.join(":").as_ref(), from);
        let left = left.into_string().expect("a text");
        left.split(':').map(str::to_owned).collect()
    }

    #[test]
    fn no_folder_of_the_repository_stays_in_any_spelling() {
        let base = TempDir::new();
        let base = base.path().canonicalize().expect("a real path");
        let at = |path: &str| base.join(path).display().to_string();
        for folder in [
            "App/.git",
            "App/node_modules/.bin",
            "App/src",
            "App2",
            "bin",
        ] {
            fs::create_dir_all(base.join(folder)).expect("a folder");
        }
        std::os::unix::fs::symlink(at("App/node_modules"), at("link")).expect("a link");
        std::os::unix::fs::symlink(at("bin"), at("App/out")).expect("a link");
        let mut folders: Vec<String> = [
            "bin",
            "App",
            "App/node_modules/.bin",
            "link/.bin",
            "bin/../App/src",
            "nowhere",
            "App2",
            "App/out",
        ]
        .map(at)
        .to_vec();
        folders.extend(["node_modules/.bin", "", "."].map(str::to_owned));
        // The same folder on a disk that does not see upper and lower case.
        if base.join("aPP").exists() {
            folders.push(at("aPP/node_modules/.bin"));
        }
        let expected = ["bin", "App2", "App/out"].map(at);
        for from in ["App", "App/src", "link/.bin"] {
            assert_eq!(left(&folders, &base.join(from)), expected, "{from}");
        }
        assert!(!is_left_out("sh", "/bin".as_ref(), &base.join("App")));
        assert!(!is_left_out("tool", at("App").as_ref(), &base.join("App")));
        write_program(&base.join("App"), "tool", ":");
        assert!(is_left_out("tool", at("App").as_ref(), &base.join("App")));
        assert!(!is_left_out("tool", at("App").as_ref(), &base));
        // Outside of a repository, each absolute folder that exists stays.
        assert_eq!(left(&folders[..2], &base), [at("bin"), at("App")]);
    }

    #[test]
    fn a_linked_worktree_leaves_out_the_main_folder_too() {
        let base = TempDir::new();
        let base = base.path().canonicalize().expect("a real path");
        let at = |path: &str| base.join(path).display().to_string();
        for folder in ["main/.git/worktrees/side", "main/bin", "side/bin", "bin"] {
            fs::create_dir_all(base.join(folder)).expect("a folder");
        }
        let folders = ["main/bin", "side/bin", "bin"].map(at);
        for main in [at("main"), "../main".to_owned()] {
            let text = format!("gitdir: {main}/.git/worktrees/side\n");
            fs::write(base.join("side/.git"), text).expect("a file");
            assert_eq!(left(&folders, &base.join("side")), [at("bin")], "{main}");
        }
        // A submodule has no main folder.
        fs::write(
            base.join("side/.git"),
            "gitdir: ../main/.git/modules/side\n",
        )
        .expect("a file");
        assert_eq!(
            left(&folders, &base.join("side")),
            [at("main/bin"), at("bin")]
        );
    }
}
