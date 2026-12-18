//! The rule of the descriptions after a description template (D341 to
//! D343, D354): the notes of the hook and of `map` for a changed part with
//! no description, and `check --base`, which fails on such a part and not
//! on an old one, warns in the mode `warn`, and says why when it has no
//! base. Each kind of each reader. Before a template: `template_state`.

use std::ffi::OsString;

use serde_json::Value;

use super::support::{Fresh, line_with};
use crate::harness::{Ran, TestRepo};

/// The line of the note of the module `name` with no description.
fn module_note(name: &str) -> String {
    format!("ikarita: no description: src/{name}.rs. Write a //! comment at the top of the file.")
}

/// Adds a module with no description to the crate of `Fresh`.
pub fn add_bare_module(fresh: &Fresh, name: &str) {
    let lib = fresh.repo.read("src/lib.rs");
    fresh
        .repo
        .write("src/lib.rs", &format!("{lib}pub mod {name};\n"));
    fresh
        .repo
        .write(&format!("src/{name}.rs"), "pub fn x() -> u8 {\n    1\n}\n");
}

/// `check --base <base>` with more variables.
pub fn check(repo: &TestRepo, base: &str, more: &[(&str, &str)]) -> Ran {
    let values: Vec<(&str, OsString)> = more
        .iter()
        .map(|(key, value)| (*key, OsString::from(value)))
        .collect();
    let env: Vec<(&str, &OsString)> = values.iter().map(|(key, value)| (*key, value)).collect();
    repo.run_with(&["check", "--base", base], &env)
}

#[test]
fn the_hook_names_each_changed_part_with_no_description_and_the_commit_passes() {
    let fresh = Fresh::with_template();
    add_bare_module(&fresh, "alpha");
    fresh.git(&["add", "-A"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "alpha"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        line_with(&ran.stderr, "no description: src/"),
        module_note("alpha")
    );
    // After a template, no line counts the parts: each line names one.
    assert!(!ran.stderr.contains("changed part"), "{}", ran.stderr);
    assert!(fresh.right("HEAD"));
    // A commit that does not touch the module says nothing of it.
    fresh.add_module("beta");
    fresh.git(&["add", "-A"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "beta"]);
    assert!(!ran.stderr.contains("no description"), "{}", ran.stderr);
}

#[test]
fn map_names_the_parts_changed_since_the_last_commit() {
    let fresh = Fresh::with_template();
    add_bare_module(&fresh, "alpha");
    let ran = fresh.tool(&["map"]);
    assert_eq!(
        line_with(&ran.stderr, "no description: src/"),
        module_note("alpha")
    );
    fresh.commit("alpha");
    let ran = fresh.tool(&["map"]);
    assert!(!ran.stderr.contains("no description"), "{}", ran.stderr);
}

#[test]
fn check_fails_on_a_changed_part_with_no_description_and_not_on_an_old_one() {
    let fresh = Fresh::with_template();
    add_bare_module(&fresh, "alpha");
    fresh.commit("alpha");
    let ran = check(&fresh.repo, "HEAD~1", &[]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.stdout.ends_with(
            "The map in docs/ikarita/ is current: 5 files.\n\
             error: no description: src/alpha.rs. Write a //! comment at the top of the file.\n\
             To make this a warning, set the variable IKARITA_DESCRIPTIONS to warn (on GitHub: a variable of the repository), or run \"ikarita check --descriptions warn\".\n"
        ),
        "{}",
        ran.stdout
    );
    // The old part with no description does not fail a later change.
    fresh.add_module("beta");
    fresh.commit("beta");
    assert_eq!(check(&fresh.repo, "HEAD~1", &[]).code, Some(0));
    // Without a base, outside CI, the rule does not run.
    assert_eq!(fresh.tool(&["check"]).code, Some(0));
    // A description repairs it.
    fresh
        .repo
        .write("src/alpha.rs", "//! The alpha module.\npub fn x() {}\n");
    fresh.commit("describe");
    assert_eq!(check(&fresh.repo, "HEAD~3", &[]).code, Some(0));
}

#[test]
fn the_mode_warn_and_the_json() {
    let fresh = Fresh::with_template();
    add_bare_module(&fresh, "alpha");
    fresh.commit("alpha");
    let ran = check(&fresh.repo, "HEAD~1", &[("IKARITA_DESCRIPTIONS", "warn")]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.stdout
            .contains("warning: no description: src/alpha.rs. Write a //! comment")
    );
    assert!(
        ran.stdout
            .contains("This is only a warning (the mode warn)")
    );
    let ran = fresh.tool(&[
        "check",
        "--base",
        "HEAD~1",
        "--descriptions",
        "warn",
        "--json",
    ]);
    assert_eq!(ran.code, Some(0));
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let result = &document["check"]["descriptions"];
    assert_eq!(result["checked"], true);
    assert_eq!(result["mode"], "warn");
    assert_eq!(result["template"], "doc");
    assert_eq!(result["base"], fresh.rev("HEAD~1"));
    assert_eq!(result["missing"][0]["label"], "alpha");
    assert_eq!(result["missing"][0]["path"], "src/alpha.rs");
    // The option wins over the variable; a wrong value is a usage error.
    let ran = check(&fresh.repo, "HEAD~1", &[("IKARITA_DESCRIPTIONS", "warn")]);
    assert_eq!(ran.code, Some(0));
    let ran = fresh.tool_in(
        fresh.root(),
        &["check", "--base", "HEAD~1", "--descriptions", "fail"],
        &[("IKARITA_DESCRIPTIONS", "warn")],
    );
    assert_eq!(ran.code, Some(1));
    let ran = fresh.tool(&["check", "--descriptions", "soft"]);
    assert_eq!(ran.code, Some(2));
    assert_eq!(
        ran.stderr,
        "ikarita: --descriptions must be fail or warn, not 'soft'. Run \"ikarita check --help\".\n"
    );
}

#[test]
fn with_no_base_the_rule_says_why_and_does_not_fail() {
    let fresh = Fresh::with_template();
    add_bare_module(&fresh, "alpha");
    fresh.commit("alpha");
    let zero = "0".repeat(40);
    for (base, reason) in [
        ("", "no base commit was given (--base or IKARITA_BASE)"),
        (zero.as_str(), "the push made a new branch"),
        (
            "1234567890abcdef1234567890abcdef12345678",
            "is not in this clone",
        ),
        (
            "HEAD~9",
            "the commit 'HEAD~9' is not in this clone (a first commit",
        ),
    ] {
        let ran = fresh.tool_in(
            fresh.root(),
            &["check"],
            &[("CI", "true"), ("IKARITA_BASE", base)],
        );
        assert_eq!(ran.code, Some(0), "{base}: {ran:?}");
        assert!(
            line_with(&ran.stderr, "were not checked").contains(reason),
            "{base}: {}",
            ran.stderr
        );
    }
    // In CI with no variable, the same note; the variable is the base.
    let ran = fresh.tool_in(fresh.root(), &["check"], &[("CI", "true")]);
    assert!(ran.stderr.contains("no base commit was given"));
    let ran = fresh.tool_in(
        fresh.root(),
        &["check"],
        &[("CI", "true"), ("IKARITA_BASE", "HEAD^1")],
    );
    assert_eq!(ran.code, Some(1), "{ran:?}");
}

#[test]
fn a_module_written_inside_a_file_counts_only_when_its_lines_change() {
    let fresh = Fresh::with_template();
    let lib = fresh.repo.read("src/lib.rs");
    fresh.repo.write(
        "src/lib.rs",
        &format!("{lib}\npub mod inner {{\n    pub fn one() -> u8 {{\n        1\n    }}\n}}\n"),
    );
    fresh.commit("inner");
    let ran = check(&fresh.repo, "HEAD~1", &[]);
    assert_eq!(ran.code, Some(1));
    assert!(
        ran.stdout.contains(
            "error: no description: src/lib.rs:8. Write a //! comment at the top of the module."
        ),
        "{}",
        ran.stdout
    );
    // A change of another line of the file does not touch it.
    let lib = fresh.repo.read("src/lib.rs");
    fresh
        .repo
        .write("src/lib.rs", &lib.replace("notes.len()", "notes.len() + 0"));
    fresh.commit("other line");
    assert_eq!(check(&fresh.repo, "HEAD~1", &[]).code, Some(0));
    let lib = fresh.repo.read("src/lib.rs");
    fresh
        .repo
        .write("src/lib.rs", &lib.replace("        1\n", "        2\n"));
    fresh.commit("inner line");
    assert_eq!(check(&fresh.repo, "HEAD~1", &[]).code, Some(1));
}

#[test]
fn a_touched_binary_of_a_crate_with_a_library_counts_with_its_root_file() {
    let fresh = Fresh::new();
    // The binary of `rust-one-crate` has a description: no failure.
    assert_eq!(check(&fresh.repo, "HEAD", &[]).code, Some(0));
    let bare = "fn main() {\n    println!(\"{}\", shop_notes::count(&[]));\n}\n";
    fresh.repo.write("src/main.rs", bare);
    fresh.commit("no description");
    // Before a template: one count, and no failure (D354).
    let ran = check(&fresh.repo, "HEAD~1", &[]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.stdout.contains("1 changed part has no description."),
        "{}",
        ran.stdout
    );
    // After a template: the rule of its language, whatever the template.
    fresh
        .repo
        .write("ikarita.toml", "[descriptions]\ntemplate = \"plain\"\n");
    fresh.commit("template");
    fresh
        .repo
        .write("src/main.rs", &bare.replace("&[]", "&[][..]"));
    fresh.commit("binary again");
    let ran = check(&fresh.repo, "HEAD~1", &[]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.stdout.contains(
            "error: no description: src/main.rs. Write a //! comment at the top of the file.\n"
        ),
        "{}",
        ran.stdout
    );
    // A change of the library alone does not touch the binary.
    let lib = fresh.repo.read("src/lib.rs");
    fresh
        .repo
        .write("src/lib.rs", &lib.replace("notes.len()", "notes.len() + 0"));
    fresh.commit("library");
    assert_eq!(check(&fresh.repo, "HEAD~1", &[]).code, Some(0));
}
