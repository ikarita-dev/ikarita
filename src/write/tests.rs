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
        "map/.git/objects/info",
        "map/.git/refs/tags",
        "map/a/.git/objects/pack",
        "map/b/.GIT/refs",
    ];
    for folder in kept {
        fs::create_dir_all(root.0.join(folder)).expect("a folder");
    }
    fs::create_dir_all(root.0.join("map/c/d/e")).expect("a folder");
    let outside = root.0.join("outside");
    fs::create_dir_all(outside.join("empty")).expect("a folder");
    std::os::unix::fs::symlink(&outside, root.0.join("map/link")).expect("a link");
    remove_empty_folders(&root.0, "map");
    assert!(outside.join("empty").is_dir(), "a link is not entered");
    for folder in kept {
        assert!(root.0.join(folder).is_dir(), "{folder}");
    }
    assert!(!root.0.join("map/c").exists(), "an empty folder is removed");
}

/// A file system with no hard link (exFAT, FAT): the link fails with
/// "not supported", and the new file is made with `O_EXCL`, which never
/// replaces a file.
#[test]
fn a_new_file_with_no_hard_link() {
    use std::io;
    use std::os::unix::fs::PermissionsExt;

    use super::Temporary;
    let root = Root(std::env::temp_dir().join(format!("write-link-test-{}", std::process::id())));
    let _ = fs::remove_dir_all(&root.0);
    fs::create_dir_all(&root.0).expect("a folder");
    let path = root.0.join("SKILL.md");
    let unsupported = |_: &std::path::Path, _: &std::path::Path| -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    };
    let temporary = Temporary::write(&root.0, b"new", 0o644).expect("a temporary file");
    temporary
        .link_new_with(&path, b"new", 0o644, unsupported)
        .expect("the second path");
    assert_eq!(fs::read(&path).expect("the file"), b"new");
    let mode = fs::metadata(&path).expect("the file").permissions().mode();
    assert_eq!(mode & 0o777, 0o644);
    let names: Vec<_> = fs::read_dir(&root.0)
        .expect("the folder")
        .flatten()
        .collect();
    assert_eq!(names.len(), 1, "the temporary file is deleted");
    // A file that is there is never replaced.
    let temporary = Temporary::write(&root.0, b"other", 0o644).expect("a temporary file");
    let error = temporary
        .link_new_with(&path, b"other", 0o644, unsupported)
        .expect_err("a file is there");
    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read(&path).expect("the file"), b"new");
    let names: Vec<_> = fs::read_dir(&root.0)
        .expect("the folder")
        .flatten()
        .collect();
    assert_eq!(names.len(), 1);
}
