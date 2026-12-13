//! The tasks and the test helper never work on another repository, even
//! inside a git hook that sets `GIT_DIR` and the other variables `GIT_*`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::test_repo::TestRepo;
use crate::{lines, name};

/// Each working file under `folder` (not the `.git` folder), with its
/// bytes, in a fixed order.
fn working_files(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    let mut stack = vec![folder.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("read a folder") {
            let path = entry.expect("read an entry").path();
            if path.file_name().is_some_and(|name| name == ".git") {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
            } else {
                let bytes = std::fs::read(&path).expect("read a file");
                found.push((path, bytes));
            }
        }
    }
    found.sort();
    found
}

/// What a change by the tasks would show in `repo`: its commits and refs
/// (with their content), its index entries and its working files. Not the
/// other bytes of `.git`, which git itself can change (lock files, the
/// stat data of the index).
#[derive(Debug, PartialEq)]
struct State {
    refs: Vec<u8>,
    head: Vec<u8>,
    index: Vec<u8>,
    files: Vec<(PathBuf, Vec<u8>)>,
}

fn state(repo: &TestRepo) -> State {
    State {
        refs: repo.git_output(&["for-each-ref", "--format=%(refname) %(objectname)"]),
        head: repo.git_output(&["symbolic-ref", "HEAD"]),
        index: repo.git_output(&["ls-files", "-s"]),
        files: working_files(repo.root()),
    }
}

/// The variables that a git hook of `other` sets.
fn hook_variables(other: &TestRepo) -> Vec<(OsString, OsString)> {
    let git_dir = other.root().join(".git");
    vec![
        ("GIT_DIR".into(), git_dir.clone().into_os_string()),
        (
            "GIT_INDEX_FILE".into(),
            git_dir.join("index").into_os_string(),
        ),
        ("GIT_WORK_TREE".into(), other.root().as_os_str().to_owned()),
        ("GIT_PREFIX".into(), OsString::new()),
    ]
}

#[test]
fn the_variables_of_a_git_hook_do_not_reach_another_repository() {
    let other = TestRepo::new();
    other.write("src/main.rs", "fn main() {}\n");
    other.track_all();
    other.commit();
    let before = state(&other);

    // The helper makes its repository where it is told, not in `other`.
    let repo = TestRepo::with_inherited(hook_variables(&other));
    repo.write_lines("src/big.rs", 351);
    repo.write("src/name.rs", "// ikarita\n");
    repo.track_all();
    repo.commit();
    assert!(repo.root().join(".git").is_dir());

    // The tasks read this repository, not `other`.
    let env = repo.env();
    let long = lines::check(repo.root(), &env).expect("lines runs");
    assert_eq!(long.len(), 1, "{long:?}");
    assert!(long[0].starts_with("src/big.rs:"), "{long:?}");
    let named = name::check(repo.root(), &env).expect("name runs");
    assert_eq!(named.len(), 1, "{named:?}");
    assert!(named[0].starts_with("src/name.rs:1:"), "{named:?}");

    assert_eq!(state(&other), before, "the other repository changed");
}
