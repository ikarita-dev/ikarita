//! The help texts and the version (10a, 10b, 10e "Help"): each help is
//! equal, byte for byte, to the text of the spec, with the version
//! `0.1.0`; each line has at most 78 characters.

use std::fs;
use std::path::Path;

use super::harness::{TestRepo, with_spec_version};

/// The first block of `text` after the line `after` (and after the line
/// `under`, when it is given) in the spec file.
fn spec_block(file: &str, under: Option<&str>, after: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs/spec")
        .join(file);
    let text = fs::read_to_string(path).expect("the spec file");
    let start = under.map_or(0, |under| text.find(under).expect("the heading"));
    let rest = &text[start..];
    let rest = &rest[rest.find(after).expect("the line before the help")..];
    let open = "```text\n";
    let rest = &rest[rest.find(open).expect("the block") + open.len()..];
    rest[..rest.find("```\n").expect("the end of the block")].to_owned()
}

fn tool_help() -> String {
    spec_block("10a-commands.md", None, "The help of the tool, exactly:")
}

fn map_help() -> String {
    spec_block(
        "10b-commands-map-check.md",
        Some("# ikarita map"),
        "## The help",
    )
}

fn check_help() -> String {
    spec_block(
        "10b-commands-map-check.md",
        Some("# ikarita check"),
        "## The help",
    )
}

fn help_of(repo: &TestRepo, args: &[&str]) -> String {
    let ran = repo.run(args);
    assert_eq!(ran.code, Some(0), "{args:?}");
    assert_eq!(ran.stderr, "", "{args:?}");
    with_spec_version(&ran.stdout)
}

#[test]
fn the_help_of_the_tool_is_the_text_of_the_spec() {
    let repo = TestRepo::new();
    for args in [
        &[][..],
        &["--help"],
        &["-h"],
        &["help"],
        &["--bogus", "--help"],
    ] {
        assert_eq!(help_of(&repo, args), tool_help(), "{args:?}");
    }
}

#[test]
fn the_help_of_map_and_check_is_the_text_of_the_spec() {
    let repo = TestRepo::new();
    for args in [
        &["map", "--help"][..],
        &["map", "-h"],
        &["help", "map"],
        &["map", "--bogus", "--help"],
        &["map", "extra", "--json", "-h"],
    ] {
        assert_eq!(help_of(&repo, args), map_help(), "{args:?}");
    }
    for args in [
        &["check", "--help"][..],
        &["help", "check"],
        &["check", "--dry-run", "-h"],
    ] {
        assert_eq!(help_of(&repo, args), check_help(), "{args:?}");
    }
}

#[test]
fn each_line_of_a_help_has_at_most_78_characters() {
    for text in [tool_help(), map_help(), check_help()] {
        for line in text.lines() {
            assert!(line.chars().count() <= 78, "{line}");
        }
    }
}

#[test]
fn the_help_runs_outside_a_repository() {
    let repo = TestRepo::new();
    let outside = repo.folder().join("tmp");
    let ran = repo
        .command(&["map", "--help"])
        .current_dir(outside)
        .output();
    let ran = super::harness::ran(ran.expect("the binary runs"));
    assert_eq!(ran.code, Some(0));
    assert_eq!(with_spec_version(&ran.stdout), map_help());
}

#[test]
fn the_version() {
    let repo = TestRepo::new();
    let ran = repo.run(&["--version"]);
    assert_eq!(ran.code, Some(0));
    assert_eq!(
        ran.stdout,
        format!("ikarita {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(ran.stderr, "");
}
