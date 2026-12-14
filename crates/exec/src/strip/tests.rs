//! The removal of the root from a text (03a, 03e).

use std::path::Path;

use super::RootText;

fn removed(root: &str, resolved: Option<&str>, text: &str) -> String {
    RootText::new(Path::new(root), resolved.map(Path::new)).remove_from_text(text)
}

#[test]
fn removes_the_root_followed_by_a_slash() {
    assert_eq!(
        removed(
            "/work/shop",
            None,
            "/work/shop/Cargo.toml and /work/shop/src/lib.rs"
        ),
        "Cargo.toml and src/lib.rs"
    );
}

#[test]
fn keeps_the_root_that_no_slash_follows_and_other_paths() {
    assert_eq!(
        removed(
            "/work/shop",
            None,
            "in /work/shop, /work/shopping/a, /work/a"
        ),
        "in /work/shop, /work/shopping/a, /work/a"
    );
}

#[test]
fn removes_the_resolved_root_as_a_whole_when_the_root_is_its_end() {
    assert_eq!(
        removed(
            "/var/folders/x",
            Some("/private/var/folders/x"),
            "/private/var/folders/x/a.go /var/folders/x/b.go"
        ),
        "a.go b.go"
    );
}

#[test]
fn a_slash_at_the_end_of_the_root_is_not_doubled() {
    assert_eq!(removed("/work/shop/", None, "/work/shop/go.mod"), "go.mod");
}

#[test]
fn keeps_bytes_that_are_not_utf_8() {
    let root = RootText::new(Path::new("/work"), None);
    assert_eq!(root.remove(b"\xff/work/a\xfe"), b"\xffa\xfe");
}

#[test]
fn removes_the_root_without_its_first_slash_at_the_start_of_a_path() {
    // cargo runs in `/` and prints the manifest from there (the
    // verification of the audit fixes, item 4).
    assert_eq!(
        removed(
            "/tmp/x",
            Some("/private/tmp/x"),
            "error\n --> tmp/x/Cargo.toml:1:9\n --> private/tmp/x/sub/Cargo.toml:2:1\n\
             tmp/x/a `tmp/x/b` (tmp/x/c) \"tmp/x/d\""
        ),
        "error\n --> Cargo.toml:1:9\n --> sub/Cargo.toml:2:1\na `b` (c) \"d\""
    );
}

#[test]
fn keeps_the_root_without_its_first_slash_inside_a_name() {
    assert_eq!(
        removed("/tmp/x", None, "a-tmp/x/b xtmp/x/c tmp/xy/d tmp/x"),
        "a-tmp/x/b xtmp/x/c tmp/xy/d tmp/x"
    );
    // A path of the tree that starts with the name of the root keeps it.
    assert_eq!(removed("/tmp/x", None, " /tmp/x/tmp/x/a"), " tmp/x/a");
}
