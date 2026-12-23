//! The help of `template` (10c, 23a): equal to the text of the spec.

use super::harness::TestRepo;
use super::help::{help_of, spec_block};

/// The help of `template` in the spec (10c, 23a).
fn template_help() -> String {
    spec_block(
        "10c-commands-open-skill.md",
        Some("# ikarita template"),
        "Its help:",
    )
}

#[test]
fn the_help_of_template_is_the_text_of_the_spec() {
    let repo = TestRepo::new();
    for args in [
        &["template", "--help"][..],
        &["help", "template"],
        &["template", "jsdoc", "-h"],
    ] {
        assert_eq!(help_of(&repo, args), template_help(), "{args:?}");
    }
}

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
