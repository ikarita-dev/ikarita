//! Which files are files of ikarita (09a).

use super::{is_own, is_temporary_name, on_disk};

#[test]
fn a_page_with_the_key_in_its_header_is_a_file_of_the_tool() {
    assert!(is_own(
        "a.md",
        b"---\ntype: Part\nx-ikarita-format: \"1\"\n---\n"
    ));
    assert!(is_own("a.md", b"---\nx-ikarita-format: \"9\"\n---\n"));
    assert!(is_own("a.md", b"---\nx-ikarita-format:"));
}

#[test]
fn each_other_page_is_foreign() {
    // No `---` first; the key after the header; not `.md`.
    assert!(!is_own("a.md", b"x-ikarita-format: \"1\"\n"));
    assert!(!is_own("a.md", b"\n---\nx-ikarita-format: \"1\"\n---\n"));
    assert!(!is_own(
        "a.md",
        b"---\ntype: Part\n---\nx-ikarita-format: \"1\"\n"
    ));
    assert!(!is_own("a.txt", b"---\nx-ikarita-format: \"1\"\n---\n"));
    assert!(!is_own("a.md", b"--- \nx-ikarita-format: \"1\"\n---\n"));
    assert!(!is_own("a.md", b""));
}

#[test]
fn the_attributes_with_the_comment_are_a_file_of_the_tool() {
    assert!(is_own(
        ".gitattributes",
        b"# x-ikarita-format: \"1\"\n* text\n"
    ));
    assert!(!is_own(
        ".gitattributes",
        b"* text\n# x-ikarita-format: \"1\"\n"
    ));
    assert!(!is_own("gitattributes", b"# x-ikarita-format: \"1\"\n"));
}

#[test]
fn the_name_of_a_temporary_file() {
    assert!(is_temporary_name(".ikarita-0123456789abcdef.tmp"));
    assert!(is_temporary_name(".ikarita-x.tmp"));
    assert!(!is_temporary_name("ikarita-x.tmp"));
    assert!(!is_temporary_name(".ikarita-x.tmp.md"));
}

#[test]
fn a_file_of_the_tool_with_cr_lf_stays_one() {
    assert!(is_own(
        "a.md",
        b"---\r\ntype: Part\r\nx-ikarita-format: \"1\"\r\n---\r\n"
    ));
    assert!(!is_own(
        "a.md",
        b"---\r\ntype: Part\r\n---\r\nx-ikarita-format: \"1\"\r\n"
    ));
    assert!(is_own(".gitattributes", b"# x-ikarita-format: \"1\"\r\n"));
}

/// A new temporary folder, deleted at the end of the test.
struct Root(std::path::PathBuf);

impl Root {
    fn new(name: &str) -> Root {
        let path = std::env::temp_dir().join(format!("folder-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("a folder");
        Root(path)
    }

    fn write(&self, path: &str) {
        let full = self.0.join(path);
        std::fs::create_dir_all(full.parent().expect("a parent")).expect("a folder");
        std::fs::write(full, "x\n").expect("a file");
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The walk of the map folder never enters a folder named `.git` (in any
/// letter case), whatever the block of another repository: a temporary
/// file in it is not a file of the tool (09a, the safety rule).
#[test]
fn the_walk_never_enters_a_git_folder() {
    let root = Root::new("walk");
    root.write("docs/ikarita/.ikarita-0011223344556677.tmp");
    root.write("docs/ikarita/a/.git/.ikarita-8899aabbccddeeff.tmp");
    root.write("docs/ikarita/a/.git/objects/.ikarita-0123456789abcdef.tmp");
    root.write("docs/ikarita/b/.GIT/.ikarita-0123456789abcdef.tmp");
    root.write("docs/ikarita/c/.ikarita-0123456789abcdef.tmp");
    let found = on_disk(&root.0).expect("a walk");
    assert_eq!(
        found.temporary,
        [
            "docs/ikarita/.ikarita-0011223344556677.tmp",
            "docs/ikarita/c/.ikarita-0123456789abcdef.tmp",
        ]
    );
}

/// The folders inside the map folder that hold `.git` (a folder, a file
/// or a symbolic link), sorted; not the map folder itself, which the
/// check 1 of the safety rule looks at.
#[test]
fn the_walk_finds_each_folder_that_holds_git() {
    let root = Root::new("repositories");
    root.write("docs/ikarita/.git/HEAD");
    root.write("docs/ikarita/z/.git");
    root.write("docs/ikarita/a/b/.git/HEAD");
    root.write("docs/ikarita/a/b/c/.git/HEAD");
    std::fs::create_dir_all(root.0.join("docs/ikarita/l")).expect("a folder");
    std::os::unix::fs::symlink("/nowhere", root.0.join("docs/ikarita/l/.git")).expect("a link");
    root.write("docs/ikarita/n/git");
    let found = on_disk(&root.0).expect("a walk");
    assert_eq!(
        found.repositories,
        [
            "docs/ikarita/a/b",
            "docs/ikarita/a/b/c",
            "docs/ikarita/l",
            "docs/ikarita/z"
        ]
    );
}
