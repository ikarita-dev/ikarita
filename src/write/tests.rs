//! The removal of the empty folders of the map folder (09a, step 6).

use std::fs;
use std::path::PathBuf;

use super::remove_empty_folders;

struct Root(PathBuf);

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The removal never enters a folder named `.git` (in any letter case),
/// whatever the block of another repository: the empty folders of a git
/// repository (`objects/info`, `refs/tags`) stay (D71).
#[test]
fn the_removal_of_empty_folders_never_enters_a_git_folder() {
    let root = Root(std::env::temp_dir().join(format!("write-test-{}", std::process::id())));
    let _ = fs::remove_dir_all(&root.0);
    let kept = [
        ".git/objects/info",
        ".git/refs/tags",
        "a/.git/objects/pack",
        "b/.GIT/refs",
    ];
    for folder in kept {
        fs::create_dir_all(root.0.join(folder)).expect("a folder");
    }
    fs::create_dir_all(root.0.join("c/d/e")).expect("a folder");
    remove_empty_folders(&root.0);
    for folder in kept {
        assert!(root.0.join(folder).is_dir(), "{folder}");
    }
    assert!(!root.0.join("c").exists(), "an empty folder is removed");
}
