//! The setup of the first map, the CI job file for a Rust, a Go and a
//! mixed repository (byte for byte), a deleted or a different CI job file,
//! the first map in CI, and each row of the table of versions (11b, 11c).

use std::fs;

use serde_json::Value;

use super::support::{Fresh, line_with};
use crate::harness::{TestRepo, with_spec_version};

/// The CI job file of 11c for ikarita 0.1.0, with the step of Go for the
/// path when there is one.
pub fn spec_job(go_mod: Option<&str>) -> String {
    let go = go_mod.map_or_else(String::new, |path| {
        format!(
            "      - uses: actions/setup-go@d8cbb8045d7f43706b9177cceb36c1f91a6644d5 # v7.1.0\n        with:\n          go-version-file: \"{path}\"\n          cache: false\n"
        )
    });
    format!(
        r#"# Written by ikarita. When you did not change this file, ikarita writes it again at a new version; else it changes only the line IKARITA_VERSION. It checks that docs/ikarita/ is the map of the code and, after a description template is chosen in ikarita.toml, that each changed part has a description.
name: ikarita
on:
  push:
  pull_request:
permissions:
  contents: read
jobs:
  check:
    name: ikarita check
    runs-on: ubuntu-latest
    timeout-minutes: 30
    env:
      IKARITA_VERSION: "0.1.0"
      RUSTUP_TOOLCHAIN: stable
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
          fetch-depth: ${{{{ github.event_name == 'pull_request' && 2 || 0 }}}}
      - uses: actions/cache@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        id: cache
        with:
          path: ~/.cargo/bin/ikarita
          key: ikarita-${{{{ env.IKARITA_VERSION }}}}-${{{{ runner.os }}}}-${{{{ runner.arch }}}}
      - name: Install ikarita
        if: steps.cache.outputs.cache-hit != 'true'
        run: cargo install ikarita --locked --version "$IKARITA_VERSION"
{go}      - name: Check the map and the descriptions
        env:
          IKARITA_BASE: ${{{{ github.event_name == 'pull_request' && 'HEAD^1' || github.event.before }}}}
          IKARITA_DESCRIPTIONS: ${{{{ vars.IKARITA_DESCRIPTIONS }}}}
        run: ikarita check
"#
    )
}

/// The CI job file that 0.1.0-alpha.2 to 0.1.0-alpha.8 wrote, for the
/// version (D343).
pub fn older_job(version: &str) -> String {
    let now = spec_job(None);
    let first = now.lines().next().expect("the first line");
    now.replace(
        first,
        "# Written by ikarita. ikarita changes only the line IKARITA_VERSION. It checks that docs/ikarita/ is the map of the code.",
    )
    .replace("          fetch-depth: ${{ github.event_name == 'pull_request' && 2 || 0 }}\n", "")
    .replace("Check the map and the descriptions\n        env:\n          IKARITA_BASE: ${{ github.event_name == 'pull_request' && 'HEAD^1' || github.event.before }}\n          IKARITA_DESCRIPTIONS: ${{ vars.IKARITA_DESCRIPTIONS }}\n", "Check the map\n")
    .replace("\"0.1.0\"", &format!("\"{version}\""))
}

/// The CI job file of 0.1.0-alpha.9: the text of now with the first line
/// of 0.1.0-alpha.9 (23a).
pub fn alpha_9_job(version: &str) -> String {
    spec_job(None)
        .replace(
            "and, after a description template is chosen in ikarita.toml, that",
            "and that",
        )
        .replace("\"0.1.0\"", &format!("\"{version}\""))
}

pub const JOB: &str = ".github/workflows/ikarita.yml";

#[test]
fn the_ci_job_file_of_a_rust_a_go_and_a_mixed_repository() {
    for (example, go_mod) in [
        ("rust-one-crate", None),
        ("go-root-module", Some("go.mod")),
        ("go-nested-modules", Some("go.mod")),
        ("mixed-root-folder", Some("go.mod")),
    ] {
        let repo = TestRepo::with_example(example);
        let ran = repo.run(&["map"]);
        assert_eq!(ran.code, Some(0), "{example}: {}", ran.stderr);
        let text = with_spec_version(&repo.read(JOB));
        assert_eq!(text, spec_job(go_mod), "{example}");
    }
}

#[test]
fn the_setup_lines_and_the_json_of_the_first_map() {
    let fresh = Fresh::bare();
    let ran = fresh.tool(&["map", "--json"]);
    assert_eq!(ran.stderr, crate::harness::SETUP_LINES);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let result = &document["map"];
    assert_eq!(result["first"], true);
    assert_eq!(
        result["setup"],
        serde_json::json!([
            { "action": "hooks-installed", "path": null, "done": true },
            { "action": "merge-driver-set", "path": null, "done": true },
            { "action": "ci-job-written", "path": JOB, "done": true }
        ])
    );
    assert_eq!(result["hooks"], "installed");
    assert_eq!(result["hooksMissing"], serde_json::json!([]));
    let codes: Vec<&str> = result["warnings"]
        .as_array()
        .expect("warnings")
        .iter()
        .filter_map(|warning| warning["code"].as_str())
        .collect();
    assert_eq!(codes, ["setup", "setup", "setup"]);
    // A later map does no setup.
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.stderr, "");
}

#[test]
fn a_deleted_or_a_different_ci_job_file_is_not_written() {
    let fresh = Fresh::new();
    fs::remove_file(fresh.root().join(JOB)).expect("a delete");
    fresh.commit("no job");
    fresh.add_module("alpha");
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    assert!(!fresh.root().join(JOB).exists());
    let fresh = Fresh::bare();
    fresh.repo.write(JOB, "name: other\n");
    let ran = fresh.tool(&["map"]);
    assert_eq!(
        line_with(&ran.stderr, "did not write"),
        "ikarita: did not write .github/workflows/ikarita.yml: a different file has this name."
    );
    assert!(
        ran.stdout
            .ends_with("Commit docs/ikarita/ with the code.\n")
    );
    assert_eq!(fresh.repo.read(JOB), "name: other\n");
}

#[test]
fn the_first_map_in_ci_writes_the_job_and_no_hook() {
    for variable in ["CI", "GITHUB_ACTIONS"] {
        let fresh = Fresh::bare();
        let ran = fresh.tool_in(fresh.root(), &["map"], &[(variable, "true")]);
        assert_eq!(
            ran.stderr,
            "ikarita: installed no git hook and no merge driver, because this runs in CI; run \"ikarita map\" in a clone on a computer to install them.\nikarita: wrote .github/workflows/ikarita.yml; CI checks the map at each push and pull request.\n"
        );
        assert!(fresh.hooks().is_empty());
        assert!(fresh.root().join(JOB).is_file());
        assert_ne!(
            fresh
                .git_ran(&["config", "--local", "merge.ikarita.driver"])
                .code,
            Some(0)
        );
    }
}

/// Writes the version of the README of the map.
pub fn set_version(fresh: &Fresh, version: &str) {
    let readme = fresh.root().join("docs/ikarita/README.md");
    let text = fs::read_to_string(&readme).expect("README.md");
    let line = text
        .lines()
        .find(|line| line.starts_with("x-ikarita-version: "))
        .expect("the version line")
        .to_owned();
    let text = text.replace(&line, &format!("x-ikarita-version: \"{version}\""));
    fs::write(&readme, text).expect("README.md");
}

/// The line of the version of the CI job file.
pub fn job_version(text: &str) -> String {
    line_with(text, "IKARITA_VERSION: \"").trim().to_owned()
}

#[test]
fn map_raises_an_older_version_and_the_ci_job_file() {
    let fresh = Fresh::new();
    set_version(&fresh, "0.0.1");
    let job = fresh.repo.read(JOB).replace(
        &job_version(&fresh.repo.read(JOB)),
        "IKARITA_VERSION: \"0.0.1\"",
    );
    fresh.repo.write(JOB, &job);
    fresh.git(&["commit", "-q", "--no-verify", "-a", "-m", "old"]);
    let check = fresh.tool(&["check"]);
    assert_eq!(check.code, Some(1));
    let tool = env!("CARGO_PKG_VERSION");
    let ran = fresh.tool(&["map"]);
    assert_eq!(
        line_with(&ran.stderr, "now has the version"),
        format!(
            "ikarita: the map now has the version {tool} (it had 0.0.1). The CI job file installs {tool}."
        )
    );
    assert_eq!(
        job_version(&fresh.repo.read(JOB)),
        format!("IKARITA_VERSION: \"{tool}\"")
    );
}

#[test]
fn the_hook_with_an_older_and_a_newer_map() {
    let fresh = Fresh::new();
    // The map of a newer tool: the commit passes with the failure line.
    set_version(&fresh, "99.0.0");
    fresh.git(&["commit", "-q", "--no-verify", "-a", "-m", "newer"]);
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "alpha"]);
    assert_eq!(ran.code, Some(0));
    let tool = env!("CARGO_PKG_VERSION");
    assert_eq!(
        line_with(&ran.stderr, "was not updated"),
        format!(
            "ikarita: the map was not updated: the map was made by ikarita 99.0.0, and this is ikarita {tool}. Run \"ikarita map\" for the details, then commit."
        )
    );
    // The map of an older tool: the hook raises it, and adds the CI job
    // file to the commit.
    set_version(&fresh, "0.0.1");
    let job = fresh.repo.read(JOB).replace(
        &job_version(&fresh.repo.read(JOB)),
        "IKARITA_VERSION: \"0.0.1\"",
    );
    fresh.repo.write(JOB, &job);
    fresh.git(&["commit", "-q", "--no-verify", "-a", "-m", "older"]);
    fresh.add_module("beta");
    fresh.commit("beta");
    let committed = fresh.git(&["show", &format!("HEAD:{JOB}")]);
    assert_eq!(
        job_version(&committed),
        format!("IKARITA_VERSION: \"{tool}\"")
    );
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
}
