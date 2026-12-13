//! The paths that git gives and that the tool gives git: a root folder
//! whose name holds a line end, and a relative `GIT_DIR` (audit M1,
//! findings 4 and 13).

use std::ffi::OsString;
use std::fs;

use super::Git;
use crate::tests::{Folder, env, setup};

#[test]
fn a_root_whose_name_holds_a_line_end_is_read_whole() {
    let folder = Folder::new();
    // A repository in `g1<LF>x`, and another one in `g1` beside it.
    let repo = folder.0.join("g1\nx");
    let other = folder.0.join("g1");
    for path in [&repo, &other] {
        fs::create_dir_all(path.join("sub")).expect("folders");
        setup(path, &["init", "-q"]);
    }
    let git = Git::find(&env(&folder.0), &folder.0).expect("git on the PATH");
    assert_eq!(git.toplevel(&repo).expect("a call"), Some(repo.clone()));
    assert_eq!(
        git.toplevel(&repo.join("sub")).expect("a call"),
        Some(repo.clone())
    );
    // A name that ends with a line end keeps it.
    let ends = folder.0.join("g2\n");
    fs::create_dir_all(&ends).expect("a folder");
    setup(&ends, &["init", "-q"]);
    assert_eq!(git.toplevel(&ends).expect("a call"), Some(ends.clone()));
}

#[test]
fn a_relative_git_dir_is_read_from_the_current_folder() {
    let folder = Folder::new();
    let repo = folder.0.join("repo");
    let sub = repo.join("sub");
    fs::create_dir_all(&sub).expect("folders");
    setup(&repo, &["init", "-q"]);
    fs::write(sub.join("a.txt"), "a").expect("a file");
    fs::write(repo.join("b.txt"), "b").expect("a file");
    setup(&repo, &["add", "."]);
    // A run in `sub` with the variables relative to `sub`.
    let mut variables = env(&folder.0);
    variables.push(("GIT_DIR".into(), OsString::from("../.git")));
    variables.push(("GIT_WORK_TREE".into(), OsString::from("..")));
    variables.push(("GIT_INDEX_FILE".into(), OsString::from("../.git/index")));
    let git = Git::find(&variables, &sub).expect("git on the PATH");
    let root = git
        .toplevel(&sub)
        .expect("a call")
        .expect("a working folder");
    assert_eq!(root.canonicalize().expect("a root"), repo);
    assert_eq!(
        git.working_paths(&root).expect("the paths"),
        [b"b.txt".to_vec(), b"sub/a.txt".to_vec()]
    );
}
