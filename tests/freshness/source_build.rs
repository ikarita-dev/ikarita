//! A build from source and a release build in one repository (11c, "The
//! builds", D161): the mark `+source`, no CI job file and no raise from a
//! build from source, and the release build that adopts its map.

use std::fs;

use serde_json::Value;

use super::setup::{JOB, job_version, set_version};
use super::support::{Fresh, line_with};

const TOOL: &str = env!("CARGO_PKG_VERSION");

const README: &str = "docs/ikarita/README.md";

/// The version line of the README of the map in the working folder.
fn map_version(fresh: &Fresh) -> String {
    line_with(&fresh.repo.read(README), "x-ikarita-version: ").to_owned()
}

fn version_line(version: &str) -> String {
    format!("x-ikarita-version: \"{version}\"")
}

/// The example with a first map of a build from source, committed with
/// its hooks.
fn from_source() -> Fresh {
    let fresh = Fresh::bare();
    fresh.set_source(true);
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    fresh.commit("map");
    fresh
}

/// The setup actions of a JSON result of `map`: `action`, then `done`.
fn setup_actions(stdout: &str) -> Vec<(String, bool)> {
    let document: Value = serde_json::from_str(stdout).expect("JSON");
    document["map"]["setup"]
        .as_array()
        .expect("setup")
        .iter()
        .map(|action| {
            (
                action["action"].as_str().expect("action").to_owned(),
                action["done"].as_bool().expect("done"),
            )
        })
        .collect()
}

#[test]
fn a_build_from_source_marks_a_new_map_and_writes_no_ci_job_file() {
    let fresh = Fresh::bare();
    fresh.set_source(true);
    let ran = fresh.tool(&["map", "--json"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(map_version(&fresh), version_line(&format!("{TOOL}+source")));
    assert!(!fresh.root().join(JOB).exists());
    assert_eq!(
        line_with(&ran.stderr, "did not write"),
        "ikarita: did not write .github/workflows/ikarita.yml: this build of ikarita is not a release, and crates.io can lack its version. The first release build that runs here writes it."
    );
    assert!(setup_actions(&ran.stdout).contains(&("ci-job-not-written".to_owned(), true)));
    assert_eq!(fresh.hooks().len(), 4, "the hooks are installed");
}

#[test]
fn a_build_from_source_keeps_an_older_version_and_the_ci_job_file() {
    let fresh = Fresh::new();
    set_version(&fresh, "0.0.1");
    fresh.git(&["commit", "-q", "--no-verify", "-a", "-m", "old"]);
    let job = fresh.repo.read(JOB);
    fresh.set_source(true);
    assert_eq!(fresh.tool(&["check"]).code, Some(0), "no map-older");
    fresh.add_module("alpha");
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        line_with(&ran.stderr, "keeps the version"),
        format!(
            "ikarita: the map keeps the version 0.0.1: this build of ikarita ({TOOL}) is not a release, so it raises no version."
        )
    );
    assert!(!ran.stderr.contains("now has the version"));
    assert_eq!(map_version(&fresh), version_line("0.0.1"));
    assert_eq!(fresh.repo.read(JOB), job);
    // The hook raises nothing either.
    fresh.add_module("beta");
    fresh.commit("beta");
    let committed = fresh.git(&["show", &format!("HEAD:{README}")]);
    assert!(committed.contains(&version_line("0.0.1")));
    assert_eq!(fresh.git(&["show", &format!("HEAD:{JOB}")]), job);
    assert!(fresh.right("HEAD"));
}

#[test]
fn a_release_build_adopts_a_map_of_a_build_from_source() {
    let fresh = from_source();
    fresh.set_source(false);
    assert_eq!(fresh.tool(&["check"]).code, Some(1), "the version differs");
    let dry = fresh.tool(&["map", "--dry-run", "--json"]);
    assert_eq!(dry.code, Some(0), "{dry:?}");
    assert!(setup_actions(&dry.stdout).contains(&("ci-job-written".to_owned(), false)));
    assert!(!fresh.root().join(JOB).exists());
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(map_version(&fresh), version_line(TOOL));
    assert_eq!(
        line_with(&ran.stderr, "wrote .github"),
        "ikarita: wrote .github/workflows/ikarita.yml; CI checks the map at each push and pull request."
    );
    assert!(
        ran.stdout
            .ends_with("  git add docs/ikarita .github/workflows/ikarita.yml\n  git commit -m \"Update the ikarita map\"\n"),
        "{}",
        ran.stdout
    );
    assert_eq!(
        job_version(&fresh.repo.read(JOB)),
        format!("IKARITA_VERSION: \"{TOOL}\"")
    );
    fresh.commit("adopted");
    assert!(fresh.right("HEAD"));
    // A later run does not write the file again after a delete.
    fs::remove_file(fresh.root().join(JOB)).expect("a delete");
    fresh.commit("no job");
    fresh.add_module("alpha");
    let again = fresh.tool(&["map"]);
    assert_eq!(again.code, Some(0), "{again:?}");
    assert!(!fresh.root().join(JOB).exists());
}

#[test]
fn a_release_build_adopts_and_raises_an_older_map_of_a_build_from_source() {
    let fresh = from_source();
    set_version(&fresh, "0.0.1+source");
    fresh.git(&["commit", "-q", "--no-verify", "-a", "-m", "old"]);
    fresh.set_source(false);
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        line_with(&ran.stderr, "now has the version"),
        format!(
            "ikarita: the map now has the version {TOOL} (it had 0.0.1+source). The CI job file installs {TOOL}."
        )
    );
    assert_eq!(map_version(&fresh), version_line(TOOL));
    assert_eq!(
        job_version(&fresh.repo.read(JOB)),
        format!("IKARITA_VERSION: \"{TOOL}\"")
    );
}

#[test]
fn the_hook_of_a_release_build_adopts_and_leaves_the_ci_job_file_unstaged() {
    let fresh = from_source();
    fresh.set_source(false);
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    let commit = fresh.git_ran(&["commit", "-q", "-m", "alpha"]);
    assert_eq!(commit.code, Some(0), "{commit:?}");
    assert_eq!(
        line_with(&commit.stderr, "wrote .github"),
        "ikarita: wrote .github/workflows/ikarita.yml; commit it, and CI checks the map at each push and pull request."
    );
    let committed = fresh.git(&["show", &format!("HEAD:{README}")]);
    assert!(committed.contains(&version_line(TOOL)));
    assert_eq!(fresh.status(), "?? .github/workflows/ikarita.yml\n");
    assert_eq!(
        job_version(&fresh.repo.read(JOB)),
        format!("IKARITA_VERSION: \"{TOOL}\"")
    );
    assert!(fresh.right("HEAD"));
}

#[test]
fn a_deleted_ci_job_file_stays_deleted_after_a_build_from_source() {
    let fresh = Fresh::new();
    fs::remove_file(fresh.root().join(JOB)).expect("a delete");
    fresh.commit("no job");
    fresh.set_source(true);
    fresh.add_module("alpha");
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    fresh.commit("alpha");
    assert_eq!(map_version(&fresh), version_line(TOOL));
    fresh.set_source(false);
    fresh.add_module("beta");
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    fresh.commit("beta");
    assert!(!fresh.root().join(JOB).exists());
}

#[test]
fn adoption_never_writes_over_a_different_ci_job_file() {
    let fresh = from_source();
    fresh.repo.write(JOB, "name: other\n");
    fresh.set_source(false);
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        line_with(&ran.stderr, "did not write"),
        "ikarita: did not write .github/workflows/ikarita.yml: a different file has this name."
    );
    assert_eq!(fresh.repo.read(JOB), "name: other\n");
    assert_eq!(map_version(&fresh), version_line(TOOL));
}

#[test]
fn a_newer_map_of_a_build_from_source_names_the_version_without_the_mark() {
    let fresh = from_source();
    set_version(&fresh, "99.0.0-alpha.1+source");
    fresh.set_source(false);
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(2), "{ran:?}");
    assert_eq!(
        ran.stderr,
        format!(
            "ikarita: the map was made by ikarita 99.0.0-alpha.1+source, a build from source that crates.io can lack, and this is ikarita {TOOL}. Install ikarita 99.0.0-alpha.1 or later: cargo install ikarita --locked --version 99.0.0-alpha.1\n"
        )
    );
}

#[test]
fn the_dry_run_of_a_build_from_source_names_no_ci_job_file() {
    let fresh = Fresh::bare();
    fresh.set_source(true);
    let ran = fresh.tool(&["map", "--dry-run"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.stdout.ends_with(
            "This repository has no map yet. Without --dry-run, the command also installs the git hooks.\n"
        ),
        "{}",
        ran.stdout
    );
}
