//! The rule of the descriptions (D341 to D343): the notes of the hook and
//! of `map` for a changed part with no description, and `check --base`,
//! which fails on such a part and not on an old one, warns in the mode
//! `warn`, and says why when it has no base. Each kind of each reader.

use std::ffi::OsString;

use serde_json::Value;

use super::support::{Fresh, line_with};
use crate::harness::{Ran, TestRepo};

/// The line of the note of the module `name` with no description.
fn module_note(name: &str) -> String {
    format!(
        "ikarita: no description: module {name} (src/{name}.rs): write a //! comment at the top of the file."
    )
}

/// Adds a module with no description to the crate of `Fresh`.
fn add_bare_module(fresh: &Fresh, name: &str) {
    let lib = fresh.repo.read("src/lib.rs");
    fresh
        .repo
        .write("src/lib.rs", &format!("{lib}pub mod {name};\n"));
    fresh
        .repo
        .write(&format!("src/{name}.rs"), "pub fn x() -> u8 {\n    1\n}\n");
}

/// `check --base <base>` with more variables.
fn check(repo: &TestRepo, base: &str, more: &[(&str, &str)]) -> Ran {
    let values: Vec<(&str, OsString)> = more
        .iter()
        .map(|(key, value)| (*key, OsString::from(value)))
        .collect();
    let env: Vec<(&str, &OsString)> = values.iter().map(|(key, value)| (*key, value)).collect();
    repo.run_with(&["check", "--base", base], &env)
}

#[test]
fn the_hook_names_each_changed_part_with_no_description_and_the_commit_passes() {
    let fresh = Fresh::new();
    add_bare_module(&fresh, "alpha");
    fresh.git(&["add", "-A"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "alpha"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        line_with(&ran.stderr, "no description: module"),
        module_note("alpha")
    );
    assert_eq!(
        line_with(&ran.stderr, "changed part"),
        "ikarita: 1 changed part has no description in the code. Write each description in the same change: \"ikarita check\" in CI fails without it. The skill ikarita gives the rule of each language."
    );
    assert!(fresh.right("HEAD"));
    // A commit that does not touch the module says nothing of it.
    fresh.add_module("beta");
    fresh.git(&["add", "-A"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "beta"]);
    assert!(!ran.stderr.contains("no description"), "{}", ran.stderr);
}

#[test]
fn map_names_the_parts_changed_since_the_last_commit() {
    let fresh = Fresh::new();
    add_bare_module(&fresh, "alpha");
    let ran = fresh.tool(&["map"]);
    assert_eq!(
        line_with(&ran.stderr, "no description: module"),
        module_note("alpha")
    );
    fresh.commit("alpha");
    let ran = fresh.tool(&["map"]);
    assert!(!ran.stderr.contains("no description"), "{}", ran.stderr);
}

#[test]
fn check_fails_on_a_changed_part_with_no_description_and_not_on_an_old_one() {
    let fresh = Fresh::new();
    add_bare_module(&fresh, "alpha");
    fresh.commit("alpha");
    let ran = check(&fresh.repo, "HEAD~1", &[]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    let short = &fresh.rev("HEAD~1")[..7];
    assert!(
        ran.stdout.ends_with(&format!(
            "The map in docs/ikarita/ is current: 4 files.\n\
             1 changed part has no description in the code (the change since {short}):\n  \
             module alpha (src/alpha.rs): write a //! comment at the top of the file.\n\
             Write each description in the code, then commit. The skill ikarita gives the rule of each language.\n\
             To make this a warning, set the variable IKARITA_DESCRIPTIONS to warn (on GitHub: a variable of the repository), or run \"ikarita check --descriptions warn\".\n"
        )),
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
    let fresh = Fresh::new();
    add_bare_module(&fresh, "alpha");
    fresh.commit("alpha");
    let ran = check(&fresh.repo, "HEAD~1", &[("IKARITA_DESCRIPTIONS", "warn")]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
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
    let fresh = Fresh::new();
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
    let fresh = Fresh::new();
    let lib = fresh.repo.read("src/lib.rs");
    fresh.repo.write(
        "src/lib.rs",
        &format!("{lib}\npub mod inner {{\n    pub fn one() -> u8 {{\n        1\n    }}\n}}\n"),
    );
    fresh.commit("inner");
    let ran = check(&fresh.repo, "HEAD~1", &[]);
    assert_eq!(ran.code, Some(1));
    assert!(
        ran.stdout.contains("  module inner (src/lib.rs:"),
        "{}",
        ran.stdout
    );
    assert!(
        ran.stdout
            .contains("write //! lines first in the braces of its mod item.")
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
fn a_crate_counts_when_its_manifest_or_its_root_file_changes() {
    let fresh = Fresh::new();
    let lib = fresh.repo.read("src/lib.rs");
    fresh.repo.write(
        "src/lib.rs",
        lib.trim_start_matches(|c| c != '\n').trim_start(),
    );
    let manifest = fresh.repo.read("Cargo.toml");
    let manifest = manifest.replace("description = \"Keeps the notes of the shop staff.\"\n", "");
    fresh.repo.write("Cargo.toml", &manifest);
    fresh.commit("no description");
    let ran = check(&fresh.repo, "HEAD~1", &[]);
    assert!(
        ran.stdout.contains(
            "  crate shop-notes (src/lib.rs): write a //! comment at the top of the file, or a description in its Cargo.toml."
        ),
        "{}",
        ran.stdout
    );
    let manifest = fresh.repo.read("Cargo.toml");
    fresh.repo.write("Cargo.toml", &format!("{manifest}\n"));
    fresh.commit("manifest");
    assert_eq!(check(&fresh.repo, "HEAD~1", &[]).code, Some(1));
    fresh.repo.write("src/main.rs", "fn main() {}\n");
    fresh.commit("main");
    let ran = check(&fresh.repo, "HEAD~1", &[]);
    assert_eq!(
        ran.code,
        Some(0),
        "a binary root file is not the main root: {}",
        ran.stdout
    );
}

/// The example, committed with its map.
fn mapped(example: &str) -> TestRepo {
    let repo = TestRepo::with_example(example);
    assert_eq!(repo.run(&["map"]).code, Some(0));
    repo.commit_all();
    repo
}

/// Commits each change with the map.
fn commit_mapped(repo: &TestRepo) {
    assert_eq!(repo.run(&["map"]).code, Some(0));
    repo.commit_all();
}

#[test]
fn the_parts_of_a_javascript_app() {
    let repo = mapped("js-one-package");
    // An old file with no description (main.tsx) does not count while it
    // does not change; a described file and a folder never count.
    let cart = repo.read("src/Cart.tsx");
    repo.write("src/Cart.tsx", &format!("{cart}\n"));
    commit_mapped(&repo);
    assert_eq!(check(&repo, "HEAD~1", &[]).code, Some(0));
    let main = repo.read("src/main.tsx");
    repo.write("src/main.tsx", &format!("{main}\n"));
    commit_mapped(&repo);
    let ran = check(&repo, "HEAD~1", &[]);
    assert_eq!(ran.code, Some(1));
    assert!(
        ran.stdout.contains(
            "  TypeScript file main.tsx (src/main.tsx): write // lines at the top of the file, with an empty line after them."
        ),
        "{}",
        ran.stdout
    );
    assert!(!ran.stdout.contains("folder"), "{}", ran.stdout);
    // The App counts when its package.json changes.
    repo.write("package.json", "{ \"name\": \"shop-web\", \"dependencies\": { \"react\": \"^19.0.0\" }, \"devDependencies\": { \"vite\": \"^7.0.0\" } }\n");
    commit_mapped(&repo);
    let ran = check(&repo, "HEAD~1", &[]);
    assert!(
        ran.stdout.contains(
            "  Vite website shop-web (package.json): write a \"description\" in the package.json, or // lines at the top of its entry file."
        ),
        "{}",
        ran.stdout
    );
}

#[test]
fn the_parts_of_a_go_module() {
    let repo = mapped("go-root-module");
    repo.write(
        "store/shelf.go",
        "package store\n\nfunc Size() int { return 1 }\n",
    );
    commit_mapped(&repo);
    let ran = check(&repo, "HEAD~1", &[]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.stdout.contains("  Go package store (store/shelf.go): write a comment that starts with \"// Package <name>\""),
        "{}",
        ran.stdout
    );
    // The module counts when its go.mod changes; its description is the
    // comment of the package in its folder.
    let package = repo.read("inventory.go");
    repo.write(
        "inventory.go",
        package.trim_start_matches(|c| c != '\n').trim_start(),
    );
    let module = repo.read("go.mod");
    repo.write("go.mod", &format!("{module}\n"));
    commit_mapped(&repo);
    let ran = check(&repo, "HEAD~1", &[]);
    assert!(
        ran.stdout
            .contains("  Go module example.com/inventory (go.mod): write the package comment"),
        "{}",
        ran.stdout
    );
    assert!(
        ran.stdout.contains("  Go package . (inventory.go)"),
        "{}",
        ran.stdout
    );
}
