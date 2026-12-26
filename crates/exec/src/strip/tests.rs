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
