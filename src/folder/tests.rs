//! Which files are files of ikarita (09a).

use super::{is_own, is_temporary_name};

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
