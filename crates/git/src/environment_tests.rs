//! The variables of git that hold a path (second verification of the
//! audit of M1, item 3). The rule: the tool sees the same files as
//! `git ls-files` that the person runs in the same folder with the same
//! environment. One test for each variable of the list, with the real git.

use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::time::Duration;

use super::{Git, PATH_VARIABLES};
use crate::tests::{Folder, env, setup};

/// The paths that the person sees: `git ls-files` of the whole working
/// folder, run in the folder with the variables, from the root.
fn person(folder: &Path, variables: &[(OsString, OsString)]) -> Vec<Vec<u8>> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let program = ikarita_exec::find_program("git", Some(&path)).expect("git on the PATH");
    let args = [
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
        "--full-name",
        "--",
        ":/",
    ];
    let call = variables.iter().fold(
        ikarita_exec::Call::new(program, folder, Duration::from_secs(60)).env_clear(),
        |call, (key, value)| call.env(key, value),
    );
    let finished = call.args(args).run().expect("git runs");
    assert!(
        finished.success(),
        "{}",
        String::from_utf8_lossy(&finished.stderr)
    );
    let mut paths: Vec<Vec<u8>> = finished
        .stdout
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(<[u8]>::to_vec)
        .collect();
    paths.sort();
    paths.dedup();
    paths
}

/// The paths that the tool sees, run in the folder with the variables.
fn tool(folder: &Path, variables: &[(OsString, OsString)]) -> Vec<Vec<u8>> {
    let git = Git::find(variables, folder).expect("git on the PATH");
    let root = git
        .toplevel(folder)
        .expect("a call")
        .expect("a working folder");
    git.working_paths(&root).expect("the paths")
}

/// A repository in `repo/` with a commit: `a.txt`, and `sub/m.rs`, which
/// is tracked and which `.gitignore` names, so that only the index lists
/// it.
fn repository(folder: &Folder) -> std::path::PathBuf {
    let repo = folder.0.join("repo");
    fs::create_dir_all(repo.join("sub")).expect("folders");
    setup(&repo, &["init", "-q"]);
    fs::write(repo.join(".gitignore"), "sub/m.rs\n").expect("a file");
    fs::write(repo.join("a.txt"), "a").expect("a file");
    fs::write(repo.join("sub/m.rs"), "m").expect("a file");
    setup(&repo, &["add", "-f", "."]);
    setup(&repo, &["commit", "-q", "-m", "x"]);
    repo
}

fn with(folder: &Folder, pairs: &[(&str, &OsString)]) -> Vec<(OsString, OsString)> {
    let mut variables = env(&folder.0);
    for (key, value) in pairs {
        variables.push((OsString::from(*key), (*value).clone()));
    }
    variables
}

/// The same files for the person and the tool, in `sub`; the person sees
/// `sub/m.rs`.
fn assert_same(sub: &Path, variables: &[(OsString, OsString)]) {
    let seen = person(sub, variables);
    assert!(seen.contains(&b"sub/m.rs".to_vec()), "{seen:?}");
    assert_eq!(tool(sub, variables), seen);
}

#[test]
fn git_index_file_is_read_from_the_top_of_the_working_folder() {
    // The form that git gives to a hook.
    let folder = Folder::new();
    let repo = repository(&folder);
    let index = OsString::from(".git/index");
    assert_same(
        &repo.join("sub"),
        &with(&folder, &[("GIT_INDEX_FILE", &index)]),
    );
}

#[test]
fn git_dir_and_git_work_tree_are_read_from_the_current_folder() {
    let folder = Folder::new();
    let repo = repository(&folder);
    let sub = repo.join("sub");
    let (dir, up) = (OsString::from("../.git"), OsString::from(".."));
    assert_same(
        &sub,
        &with(&folder, &[("GIT_DIR", &dir), ("GIT_WORK_TREE", &up)]),
    );
    // GIT_WORK_TREE alone relative.
    let absolute = repo.join(".git").into_os_string();
    assert_same(
        &sub,
        &with(&folder, &[("GIT_DIR", &absolute), ("GIT_WORK_TREE", &up)]),
    );
}

#[test]
fn git_object_directory_is_read_from_the_current_folder() {
    // git looks for the repository with it from the current folder.
    let folder = Folder::new();
    let repo = repository(&folder);
    let objects = OsString::from("../.git/objects");
    assert_same(
        &repo.join("sub"),
        &with(&folder, &[("GIT_OBJECT_DIRECTORY", &objects)]),
    );
}

#[test]
fn git_common_dir_is_read_from_the_current_folder() {
    // A linked working folder `tree/` of the repository.
    let folder = Folder::new();
    let repo = repository(&folder);
    let tree = folder.0.join("tree");
    setup(&repo, &["worktree", "add", "-q", &tree.to_string_lossy()]);
    let sub = tree.join("sub");
    let dir = repo.join(".git/worktrees/tree").into_os_string();
    let common = OsString::from("../../repo/.git");
    let top = tree.clone().into_os_string();
    assert_same(
        &sub,
        &with(
            &folder,
            &[
                ("GIT_DIR", &dir),
                ("GIT_WORK_TREE", &top),
                ("GIT_COMMON_DIR", &common),
            ],
        ),
    );
}

#[test]
fn git_alternate_object_directories_does_not_change_the_files() {
    // git reads a relative folder of it from the top of the working
    // folder, and `ls-files` reads no object: it is not in the list.
    let folder = Folder::new();
    let repo = repository(&folder);
    let alternate = OsString::from("../.git/objects:.git/objects");
    assert_same(
        &repo.join("sub"),
        &with(&folder, &[("GIT_ALTERNATE_OBJECT_DIRECTORIES", &alternate)]),
    );
}

#[test]
fn the_list_holds_only_the_variables_that_git_reads_from_the_current_folder() {
    assert_eq!(
        PATH_VARIABLES[..],
        [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_OBJECT_DIRECTORY",
            "GIT_COMMON_DIR"
        ][..]
    );
}
