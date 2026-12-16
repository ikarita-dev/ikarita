//! A shared folder of hooks (`core.hooksPath`, for example `~/.githooks`
//! for all the repositories of a person; 11b, "The command hooks", D188
//! to D190): `map` and `check` print one short line, `open` and `share`
//! print none; `ikarita hooks` writes the hooks of ikarita there only when
//! a person runs it, keeps the hook that was there, and a second run
//! changes nothing. The hooks do nothing in a repository with no map and
//! in a folder that is not a git repository.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::support::{Fresh, write_script};
use crate::harness::Ran;

const EVENTS: [&str; 4] = [
    "pre-commit",
    "pre-merge-commit",
    "post-commit",
    "post-merge",
];

/// The one line of `map` and `check` when the hooks of a folder that
/// `ikarita hooks` can write do not run ikarita (10d, `hooks-missing`).
pub fn short_line(folder: &str) -> String {
    format!(
        "ikarita: the map does not update at each commit: the git hooks in {folder} do not run ikarita. Run \"ikarita hooks\" to add them.\n"
    )
}

/// The one line of `map` and `check` when a person must add the line to
/// the hooks of the repository (a folder inside it, a hook manager).
pub const SHORT_LINES: &str = "ikarita: the map does not update at each commit: the git hooks of this repository do not run ikarita. Run \"ikarita hooks\" to see the lines to add.\n";

/// The line of the merge setting.
const SET: &str = "ikarita: set the merge driver \"ikarita\" in the git setting of this clone.\n";

/// The other hook of the person in the shared folder: it adds a line to
/// a file of the home folder, and prints nothing.
const OTHER: &str =
    "echo \"$(basename \"$0\") $(basename \"$(pwd -P)\")\" >> \"$HOME/other-hook.log\"";

/// The shared folder of the tests: `~/.githooks` in the home folder of
/// the harness, outside each repository.
fn shared(fresh: &Fresh) -> PathBuf {
    fresh.repo.folder().join("home/.githooks")
}

/// A mapped repository whose git uses `~/.githooks`, with the other hook
/// of the person as `pre-commit` and `post-commit` there.
fn with_shared() -> Fresh {
    let fresh = Fresh::bare();
    fresh.git(&["config", "core.hooksPath", "~/.githooks"]);
    for event in ["pre-commit", "post-commit"] {
        write_script(&shared(&fresh).join(event), OTHER);
    }
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    fresh.commit("map");
    fresh
}

/// Each file under the folder, with its bytes.
fn files(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut stack = vec![folder.to_path_buf()];
    while let Some(next) = stack.pop() {
        for entry in fs::read_dir(&next).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let name = path.strip_prefix(folder).expect("inside");
                found.insert(
                    name.to_string_lossy().into_owned(),
                    fs::read(&path).unwrap_or_default(),
                );
            }
        }
    }
    found
}

/// The lines that the other hook wrote.
fn other_log(fresh: &Fresh) -> String {
    fs::read_to_string(fresh.repo.folder().join("home/other-hook.log")).unwrap_or_default()
}

#[test]
fn map_and_check_print_one_short_line_and_open_and_share_print_none() {
    let fresh = with_shared();
    let line = short_line("~/.githooks");
    assert_eq!(fresh.tool(&["map"]).stderr, line);
    assert_eq!(fresh.tool(&["check"]).stderr, line);
    let ran = fresh.tool(&["check", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    assert_eq!(document["check"]["hooks"], "missing");
    assert_eq!(document["check"]["hooksMissing"], serde_json::json!(EVENTS));
    assert_eq!(document["check"]["warnings"][0]["code"], "hooks-missing");
    let ran = fresh.tool(&["open", "--out", "../tmp/map.html"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""), "{ran:?}");
    // The share fails at the network, after the setup.
    let ran = fresh.tool(&["share", "--service", "http://localhost:9"]);
    assert_eq!(ran.code, Some(2));
    assert!(!ran.stderr.contains("does not update"), "{}", ran.stderr);
    // No command but `hooks` writes into the shared folder.
    assert_eq!(
        files(&shared(&fresh)).keys().collect::<Vec<_>>(),
        ["post-commit", "pre-commit"]
    );
}

#[test]
fn hooks_adds_the_hooks_once_and_keeps_the_other_hook() {
    let fresh = with_shared();
    let before = files(&shared(&fresh));
    let ran = fresh.tool(&["hooks"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        ran.stdout,
        "The git hooks in ~/.githooks run ikarita. The map updates at each commit.\n"
    );
    assert_eq!(
        ran.stderr,
        format!(
            "ikarita: installed the git hooks pre-commit, pre-merge-commit, post-commit and post-merge; they keep the map current at each commit and merge.\n\
             ikarita: kept the hook pre-commit that was there; it runs first, as before-ikarita/pre-commit.\n\
             ikarita: kept the hook post-commit that was there; it runs after ikarita, as before-ikarita/post-commit.\n{SET}"
        )
    );
    let after = files(&shared(&fresh));
    for event in EVENTS {
        let text = String::from_utf8_lossy(&after[event]).into_owned();
        assert!(
            text.starts_with("#!/bin/sh\n# Written by ikarita (shared hook script 1)."),
            "{text}"
        );
    }
    for event in ["pre-commit", "post-commit"] {
        assert_eq!(after[&format!("before-ikarita/{event}")], before[event]);
    }
    // A second run changes nothing and prints only its result.
    let ran = fresh.tool(&["hooks"]);
    assert_eq!((ran.code, ran.stderr.as_str()), (Some(0), ""));
    assert_eq!(files(&shared(&fresh)), after);
    assert_eq!(fresh.tool(&["check"]).stderr, "");
    assert_eq!(fresh.tool(&["map"]).stderr, "");
    // A commit gets the map, and the other hook still runs.
    let _ = fs::remove_file(fresh.repo.folder().join("home/other-hook.log"));
    fresh.add_module("alpha");
    fresh.commit("alpha");
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
    assert_eq!(other_log(&fresh), "pre-commit repo\npost-commit repo\n");
    let ran = fresh.tool(&["hooks", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let result = &document["hooks"];
    assert_eq!(result["shared"], true);
    assert_eq!(result["hooks"], "installed");
    assert_eq!(result["hooksMissing"], serde_json::json!([]));
    assert_eq!(result["setup"], serde_json::json!([]));
    let folder = shared(&fresh).canonicalize().expect("a folder");
    let named = PathBuf::from(result["folder"].as_str().expect("a path"));
    assert_eq!(named.canonicalize().expect("a folder"), folder);
}

/// Runs a program in a folder with the environment of the tests.
fn run_in(fresh: &Fresh, folder: &Path, program: &str, args: &[&str]) -> Ran {
    crate::harness::ran(
        fresh
            .program(program, folder, args)
            .output()
            .expect("it runs"),
    )
}

#[test]
fn the_shared_hooks_do_nothing_with_no_map_and_outside_git() {
    let fresh = with_shared();
    assert_eq!(fresh.tool(&["hooks"]).code, Some(0));
    // From now on, `ikarita` on the `PATH` and at the path of the scripts
    // only records that it ran.
    let called = fresh.repo.folder().join("tool-called");
    let tool = fresh.repo.folder().join("bin/ikarita");
    fs::remove_file(&tool).expect("the link");
    write_script(&tool, &format!("echo \"$@\" >> '{}'", called.display()));
    // A git repository with no map of ikarita, with the shared folder.
    let other = fresh.repo.folder().join("other");
    fs::create_dir_all(&other).expect("a folder");
    let git = |args: &[&str]| {
        let ran = run_in(&fresh, &other, "git", args);
        assert_eq!(ran.code, Some(0), "git {args:?}: {ran:?}");
        ran
    };
    git(&["-c", "init.defaultBranch=main", "init", "-q"]);
    git(&["config", "core.hooksPath", "~/.githooks"]);
    fs::write(other.join("a.txt"), "a\n").expect("a file");
    git(&["add", "-A"]);
    let start = Instant::now();
    let ran = git(&["commit", "-q", "-m", "a"]);
    assert_eq!((ran.stdout.as_str(), ran.stderr.as_str()), ("", ""));
    git(&["checkout", "-q", "-b", "side"]);
    fs::write(other.join("b.txt"), "b\n").expect("a file");
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "b"]);
    git(&["checkout", "-q", "main"]);
    let ran = git(&["merge", "-q", "--no-ff", "-m", "merge", "side"]);
    assert_eq!((ran.stdout.as_str(), ran.stderr.as_str()), ("", ""));
    assert!(start.elapsed() < Duration::from_secs(10));
    assert!(!called.exists(), "the tool ran");
    assert_eq!(
        git(&["status", "--short", "--untracked-files=all"]).stdout,
        ""
    );
    assert_eq!(
        git(&["ls-files"]).stdout,
        "a.txt\nb.txt\n",
        "no file was added"
    );
    // The other hook of the person still ran at each commit.
    assert!(other_log(&fresh).contains("pre-commit other\npost-commit other\n"));
    // Each script, run in a folder that is not a git repository.
    let plain = fresh.repo.folder().join("plain");
    fs::create_dir_all(&plain).expect("a folder");
    for event in EVENTS {
        let script = shared(&fresh).join(event).to_string_lossy().into_owned();
        let start = Instant::now();
        let ran = run_in(&fresh, &plain, "sh", &[&script]);
        assert!(start.elapsed() < Duration::from_secs(2), "{event}");
        assert_eq!(
            (ran.code, ran.stdout.as_str(), ran.stderr.as_str()),
            (Some(0), "", ""),
            "{event}"
        );
    }
    assert!(files(&plain).is_empty());
    assert!(!called.exists(), "the tool ran");
}

#[test]
fn hooks_without_a_hooks_path_installs_into_the_clone() {
    let fresh = Fresh::new();
    for event in EVENTS {
        fs::remove_file(fresh.root().join(".git/hooks").join(event)).expect("a hook");
    }
    let ran = fresh.tool(&["hooks"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        ran.stdout,
        "The git hooks in .git/hooks run ikarita. The map updates at each commit.\n"
    );
    assert!(ran.stderr.contains("installed the git hooks"));
    let mut events = EVENTS.map(str::to_owned).to_vec();
    events.sort();
    assert_eq!(fresh.hooks(), events);
    let ran = fresh.tool(&["hooks", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    assert_eq!(document["hooks"]["shared"], false);
    assert_eq!(document["hooks"]["folder"], ".git/hooks");
}
