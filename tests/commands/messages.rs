//! Each message of `map` and `check` (10d, 10e "Each message"): the case,
//! the line on standard error, the exit code, and `code` and `message` of
//! the JSON.

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use serde_json::Value;

use super::harness::{Ran, TestRepo, without_setup};
use super::help::the_commands_are;

/// Checks the one error line, the exit code 2 and the JSON error object.
pub fn assert_error(text: &Ran, json: &Ran, code: &str, message: &str) {
    assert_eq!(text.code, Some(2), "{}", text.stderr);
    assert_eq!(text.stdout, "");
    let first = text.stderr.lines().next().unwrap_or_default();
    assert_eq!(first, format!("ikarita: {message}"));
    assert_eq!(json.code, Some(2));
    assert_eq!(json.stderr, text.stderr, "the same lines with --json");
    let document: Value = serde_json::from_str(&json.stdout).expect("JSON");
    assert_eq!(document["error"]["code"], code);
    assert_eq!(document["error"]["message"], message);
    let details: Vec<String> = text
        .stderr
        .lines()
        .skip(1)
        .map(|line| line.trim_start_matches("  ").to_owned())
        .collect();
    let json_details: Vec<String> = document["error"]["details"]
        .as_array()
        .expect("details")
        .iter()
        .filter_map(|line| line.as_str().map(str::to_owned))
        .collect();
    assert_eq!(json_details.len().min(20), details.len().min(20));
}

/// Runs `map` and `map --json` (or `check`) and checks the error.
fn error_of(repo: &TestRepo, command: &str, code: &str, message: &str) {
    let text = repo.run(&[command]);
    let json = repo.run(&[command, "--json"]);
    assert_error(&text, &json, code, message);
}

#[test]
fn each_usage_error_of_map_and_check() {
    let repo = TestRepo::new();
    let cases: &[(&[&str], &str)] = &[
        (
            &["map", "--bogus"],
            "unknown option '--bogus' for \"ikarita map\". Run \"ikarita map --help\".",
        ),
        (
            &["check", "--dry-run"],
            "unknown option '--dry-run' for \"ikarita check\". Run \"ikarita check --help\".",
        ),
        (
            &["map", "--dry-run", "--dry-run"],
            "the option --dry-run is given two times. Give it one time.",
        ),
        (
            &["check", "view=change"],
            "\"ikarita check\" takes no argument and got 'view=change'. Run \"ikarita check --help\".",
        ),
    ];
    let unknown = format!("unknown command 'mapp'. {}", the_commands_are());
    let cases: Vec<(&[&str], &str)> = [(&["mapp"][..], unknown.as_str())]
        .into_iter()
        .chain(cases.iter().copied())
        .collect();
    for (args, message) in cases {
        let text = repo.run(args);
        let mut with_json = args.to_vec();
        with_json.push("--json");
        let json = repo.run(&with_json);
        assert_error(&text, &json, "usage", message);
        assert_eq!(text.stderr, format!("ikarita: {message}\n"));
    }
    // A usage error changes nothing, also outside a repository: the
    // arguments are checked before git runs.
    let outside = repo.folder().join("tmp");
    let ran = repo
        .command(&["map", "--bogus"])
        .current_dir(&outside)
        .output();
    assert_eq!(super::harness::ran(ran.expect("runs")).code, Some(2));
}

#[test]
fn not_a_repository() {
    let repo = TestRepo::new();
    let message = "the current folder is not inside the working folder of a git repository. Run the command inside the repository to map.";
    let tmp = repo.folder().join("tmp");
    repo.git(&["init", "-q", "--bare", "../tmp/bare.git"]);
    for folder in [tmp.clone(), tmp.join("bare.git"), repo.root.join(".git")] {
        let run = |args: &[&str]| {
            let output = repo.command(args).current_dir(&folder).output();
            super::harness::ran(output.expect("the binary runs"))
        };
        for command in ["map", "check"] {
            assert_error(
                &run(&[command]),
                &run(&[command, "--json"]),
                "not-a-repository",
                message,
            );
        }
    }
}

/// A folder with a fake `git` that runs the body, and nothing else.
fn fake_git(repo: &TestRepo, body: &str) -> OsString {
    let bin = repo.folder().join("tmp/fake-bin");
    fs::create_dir_all(&bin).expect("a folder");
    let text = bin.join("git.text");
    fs::write(&text, format!("#!/bin/sh\n{body}\n")).expect("a script");
    // Another process writes the program, so that no thread of this
    // process has it open for writing while a program starts.
    let status = std::process::Command::new("/bin/cp")
        .arg(&text)
        .arg(bin.join("git"))
        .status()
        .expect("cp runs");
    assert!(status.success());
    fs::set_permissions(bin.join("git"), fs::Permissions::from_mode(0o755)).expect("a mode");
    bin.into_os_string()
}

#[test]
fn git_missing_and_too_old() {
    let repo = TestRepo::with_example("rust-one-crate");
    let empty = repo.folder().join("tmp/empty");
    fs::create_dir_all(&empty).expect("a folder");
    let path = empty.into_os_string();
    for command in ["map", "check"] {
        let text = repo.run_with(&[command], &[("PATH", &path)]);
        let json = repo.run_with(&[command, "--json"], &[("PATH", &path)]);
        assert_error(
            &text,
            &json,
            "git-missing",
            "the command \"git\" was not found. Install git 2.31 or later, then run the command again.",
        );
    }
    let old = fake_git(&repo, "echo 'git version 2.30.0'");
    for command in ["map", "check"] {
        let text = repo.run_with(&[command], &[("PATH", &old)]);
        let json = repo.run_with(&[command, "--json"], &[("PATH", &old)]);
        assert_error(
            &text,
            &json,
            "git-too-old",
            "this is git 2.30.0, and ikarita needs git 2.31 or later. Install a newer git, then run the command again.",
        );
    }
}

#[test]
fn git_failed() {
    let repo = TestRepo::with_example("rust-one-crate");
    let real = std::env::var_os("PATH").unwrap_or_default();
    let git = ikarita_exec::find_program("git", Some(&real)).expect("git");
    let body = format!(
        "case \"$3\" in ls-files) echo 'fatal: the index is broken' >&2; echo 'a second line' >&2; exit 128;; esac\nexec '{}' \"$@\"",
        git.display()
    );
    let bin = fake_git(&repo, &body);
    let mut path = bin;
    path.push(":");
    path.push(&real);
    for command in ["map", "check"] {
        let text = repo.run_with(&[command], &[("PATH", &path)]);
        let json = repo.run_with(&[command, "--json"], &[("PATH", &path)]);
        assert_error(
            &text,
            &json,
            "git-failed",
            "\"git ls-files\" failed: fatal: the index is broken. Run the command again; if it fails again, run that git command to see why.",
        );
        assert_eq!(text.stderr.lines().nth(1), Some("  a second line"));
    }
}

#[test]
fn read_failed() {
    let repo = TestRepo::with_example("rust-one-crate");
    // A file of the crate that no reader reads; the core reads it for its
    // hash.
    repo.write("src/notes.txt", "x\n");
    let file = repo.root.join("src/notes.txt");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).expect("a mode");
    if fs::read(&file).is_ok() {
        // The tests run as a user who can read each file (root).
        return;
    }
    let text = repo.run(&["map"]);
    let json = repo.run(&["map", "--json"]);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).expect("a mode");
    assert_error(
        &text,
        &json,
        "read-failed",
        "src/notes.txt cannot be read (Permission denied). Check the file and its permissions, then run the command again.",
    );
}

#[test]
fn write_failed() {
    let repo = TestRepo::with_example("rust-one-crate");
    fs::create_dir_all(repo.root.join("docs")).expect("a folder");
    let docs = repo.root.join("docs");
    fs::set_permissions(&docs, fs::Permissions::from_mode(0o555)).expect("a mode");
    let text = repo.run(&["map"]);
    let json = repo.run(&["map", "--json"]);
    fs::set_permissions(&docs, fs::Permissions::from_mode(0o755)).expect("a mode");
    if text.code == Some(0) {
        super::harness::note("this user can write in a read-only folder");
        return;
    }
    let message = json_message(&json);
    assert!(message.contains(" cannot be written ("), "{message}");
    assert_error(&text, &json, "write-failed", &message);
    assert!(!Path::new(&repo.root.join("docs/ikarita")).exists());
}

fn json_message(ran: &Ran) -> String {
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    document["error"]["message"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn the_map_folder_is_blocked() {
    let blocked = |setup: &dyn Fn(&TestRepo), message: &str| {
        let repo = TestRepo::with_example("rust-one-crate");
        setup(&repo);
        let before = repo.all_files();
        error_of(&repo, "map", "map-folder-blocked", message);
        assert!(repo.all_files() == before, "map wrote a file");
    };
    blocked(
        &|repo| repo.write("docs/ikarita", "a file\n"),
        "docs/ikarita is not a folder. Move it away, then run \"ikarita map\" again.",
    );
    blocked(
        &|repo| repo.write("docs/ikarita/README.md", "# A person wrote it\n"),
        "docs/ikarita/README.md was not made by ikarita, and the map needs this path. Move it out of docs/ikarita/, then run \"ikarita map\" again.",
    );
    blocked(
        &|repo| repo.write("docs/ikarita/README.md/inside.txt", "x\n"),
        "docs/ikarita/README.md is a folder, and the map needs this path for a page. Move it out of docs/ikarita/, then run \"ikarita map\" again.",
    );
    blocked(
        &|repo| repo.write("docs/ikarita/crate", "x\n"),
        "docs/ikarita/crate is a file, and the map needs a folder there. Move it out of docs/ikarita/, then run \"ikarita map\" again.",
    );
}

#[test]
fn a_foreign_file_is_kept_with_a_warning() {
    let repo = TestRepo::with_example("rust-one-crate");
    repo.write("docs/ikarita/notes.txt", "a person wrote it\n");
    let warning = "docs/ikarita/notes.txt was not made by ikarita. Move it out of docs/ikarita/: ikarita owns this folder.";
    for args in [&["map", "--dry-run"][..], &["map"], &["map"]] {
        let ran = repo.run(args);
        assert_eq!(ran.code, Some(0));
        assert_eq!(without_setup(&ran.stderr), format!("ikarita: {warning}\n"));
    }
    let ran = repo.run(&["map", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    assert_eq!(document["map"]["foreign"][0], "docs/ikarita/notes.txt");
    assert_eq!(document["map"]["warnings"][0]["code"], "foreign-file");
    assert_eq!(document["map"]["warnings"][0]["message"], warning);
    assert_eq!(repo.read("docs/ikarita/notes.txt"), "a person wrote it\n");
}

/// `tool-older`; for a map version with a pre-release part, the repair
/// gives the exact version (D157).
#[test]
fn tool_older() {
    for (version, install) in [
        ("999.0.0", "cargo install ikarita --locked"),
        (
            "999.0.0-alpha.1",
            "cargo install ikarita --locked --version 999.0.0-alpha.1",
        ),
    ] {
        let repo = TestRepo::with_example("rust-one-crate");
        assert_eq!(repo.run(&["map"]).code, Some(0));
        let readme = repo.read("docs/ikarita/README.md").replace(
            &format!("x-ikarita-version: \"{}\"", env!("CARGO_PKG_VERSION")),
            &format!("x-ikarita-version: \"{version}\""),
        );
        repo.write("docs/ikarita/README.md", &readme);
        let before = repo.all_files();
        let message = format!(
            "the map was made by ikarita {version}, and this is ikarita {}. Install ikarita {version} or later: {install}",
            env!("CARGO_PKG_VERSION")
        );
        error_of(&repo, "map", "tool-older", &message);
        error_of(&repo, "check", "tool-older", &message);
        assert!(repo.all_files() == before, "a file changed");
    }
}
