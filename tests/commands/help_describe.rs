//! The help of `describe` (10c, 29b): equal to the text of the spec; and
//! the command `template` that is gone (D590).

use super::harness::TestRepo;
use super::help::{help_of, spec_block};

#[test]
fn the_help_of_describe_is_the_text_of_the_spec() {
    let help = spec_block(
        "10c-commands-open-skill.md",
        Some("# ikarita describe"),
        "Its help:",
    );
    let repo = TestRepo::with_example("rust-one-crate");
    for args in [&["describe", "--help"][..], &["help", "describe"]] {
        assert_eq!(help_of(&repo, args), help, "{args:?}");
    }
}

/// `template` is no command and in no help; for one release it says what
/// replaced it (D590).
#[test]
fn the_command_template_is_gone() {
    let repo = TestRepo::with_example("rust-one-crate");
    for args in [
        &["template"][..],
        &["template", "doc"],
        &["template", "custom", "--text", "x"],
        &["template", "--help"],
        &["help", "template"],
    ] {
        let ran = repo.run(args);
        assert_eq!(ran.code, Some(2), "{args:?}: {ran:?}");
        assert_eq!(
            ran.stderr,
            "ikarita: \"ikarita template\" is gone: there is nothing to choose, each description goes into docs/ikarita/descriptions/. Write one with: ikarita describe <part> \"<what it does>\"\n"
        );
    }
    let ran = repo.run(&["template", "--json"]);
    assert!(ran.stdout.contains("\"command-removed\""), "{}", ran.stdout);
    assert!(!help_of(&repo, &["--help"]).contains("template"));
}
