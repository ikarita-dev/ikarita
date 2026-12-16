//! An older `ikarita` first on the `PATH` (11b, "The hook scripts" and
//! "The driver command"; audit of M3, new minor point): the published
//! 0.1.0-alpha.1 has only `map` and `check`, so `help hook`, `hook` and
//! `merge-driver` give it a usage error (exit 2). The hook scripts and the
//! driver then run the binary that wrote them, with no line of the older
//! tool, else (the driver) the normal text merge of git; a real result of
//! the tool is never run again.

use std::ffi::OsString;
use std::fs;

use super::support::{Fresh, write_script};
use crate::harness::{BINARY, Ran, ran};

/// The usage error of 0.1.0-alpha.1 for `hook`.
const ALPHA_HOOK: &str =
    "ikarita: unknown command 'hook'. The commands are map and check. Run \"ikarita --help\".";

/// A fake `ikarita` in the folder `old/`, first on the `PATH`, then the
/// `PATH` of the tests. The script gets the folder of the fake.
fn first(fresh: &Fresh, body: impl FnOnce(&std::path::Path) -> String) -> OsString {
    let old = fresh.repo.folder().join("old");
    write_script(&old.join("ikarita"), &body(&old));
    let mut path = old.into_os_string();
    path.push(":");
    path.push(fresh.path());
    path
}

/// A fake `ikarita` that answers each command as 0.1.0-alpha.1 answers an
/// unknown command, and keeps its arguments in `old/calls`.
fn alpha_first(fresh: &Fresh) -> OsString {
    first(fresh, |_| {
        "w=$1; [ \"$1\" = help ] && w=$2\n\
         echo \"ikarita: unknown command '$w'. The commands are map and check. Run \\\"ikarita --help\\\".\" >&2\n\
         echo \"$*\" >> \"$(dirname \"$0\")/calls\"\n\
         exit 2"
            .to_owned()
    })
}

/// The commands that the fake older tool received, one per line.
fn alpha_calls(fresh: &Fresh) -> String {
    fs::read_to_string(fresh.repo.folder().join("old/calls")).unwrap_or_default()
}

/// Runs git in the root with the `PATH`.
fn git_with(fresh: &Fresh, path: &OsString, args: &[&str]) -> Ran {
    let mut command = fresh.git_command(fresh.root(), args);
    command.env("PATH", path);
    ran(command.output().expect("git runs"))
}

/// A commit with `alpha.1` first on the `PATH`: the hooks run the binary
/// that wrote them, so the commit has a right map.
#[test]
fn an_older_tool_first_on_the_path_still_gives_a_right_map_at_a_commit() {
    let fresh = Fresh::new();
    let path = alpha_first(&fresh);
    fresh.add_module("alpha");
    assert_eq!(git_with(&fresh, &path, &["add", "-A"]).code, Some(0));
    let ran = git_with(&fresh, &path, &["commit", "-q", "-m", "alpha"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    // Only the silent probe reached the older tool: no line of it shows.
    assert_eq!(alpha_calls(&fresh), "help hook\n".repeat(2), "{ran:?}");
    assert!(!ran.stderr.contains("unknown command"), "{}", ran.stderr);
    assert!(fresh.right("HEAD"), "{ran:?}");
    assert_eq!(fresh.status(), "");
}

/// Only `alpha.1` is left (the binary of the scripts is gone): a commit
/// prints its usage error one time, which tells to update it.
#[test]
fn with_only_an_older_tool_a_commit_prints_its_usage_error_one_time() {
    let fresh = Fresh::new();
    let path = alpha_first(&fresh);
    fs::remove_file(fresh.repo.folder().join("bin/ikarita")).expect("a delete");
    fresh.add_module("alpha");
    assert_eq!(git_with(&fresh, &path, &["add", "-A"]).code, Some(0));
    let ran = git_with(&fresh, &path, &["commit", "-q", "-m", "alpha"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(ran.stderr, format!("{ALPHA_HOOK}\n"));
    assert!(!fresh.right("HEAD"), "{ran:?}");
}

/// A tool with `hook` first on the `PATH`: its lines on standard error
/// reach the person unchanged, one time for each hook, and the probe
/// prints nothing.
#[test]
fn the_lines_of_a_working_hook_still_show() {
    let fresh = Fresh::new();
    let path = first(&fresh, |_| {
        format!(
            "[ \"$1\" = hook ] && echo \"ikarita: a line of the hook $2\" >&2\n\
             [ \"$1\" = help ] && echo \"ikarita: a line of help\" >&2\n\
             exec '{BINARY}' \"$@\""
        )
    });
    fresh.add_module("alpha");
    assert_eq!(git_with(&fresh, &path, &["add", "-A"]).code, Some(0));
    let ran = git_with(&fresh, &path, &["commit", "-q", "-m", "alpha"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        ran.stderr,
        "ikarita: a line of the hook pre-commit\nikarita: a line of the hook post-commit\n"
    );
    assert!(fresh.right("HEAD"), "{ran:?}");
}

/// A merge of two branches that both changed the map, with `alpha.1`
/// first on the `PATH`: the driver of the binary that set it keeps the
/// page, and the hook makes the map again (D72): no conflict.
#[test]
fn an_older_tool_first_on_the_path_still_merges_the_map_with_no_conflict() {
    let fresh = Fresh::new();
    fresh.add_module("alpha");
    fresh.commit("alpha");
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.add_module("beta");
    fresh.commit("side");
    fresh.git(&["checkout", "-q", "main"]);
    fresh.add_bin_module("gamma");
    fresh.commit("main");
    let path = alpha_first(&fresh);
    let ran = git_with(&fresh, &path, &["merge", "-q", "--no-edit", "side"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(alpha_calls(&fresh).contains("merge-driver"), "{ran:?}");
    assert!(
        !alpha_calls(&fresh)
            .lines()
            .any(|call| call.starts_with("hook"))
    );
    assert!(!ran.stderr.contains("unknown command"), "{}", ran.stderr);
    assert!(fresh.right("HEAD"), "{ran:?}");
    assert_eq!(fresh.status(), "");
}

/// A repository with `docs/ikarita/notes.txt` (three lines) committed;
/// `side` changes line 3 and `main` line 1: a text merge has no conflict.
fn notes() -> Fresh {
    let fresh = Fresh::new();
    let file = "docs/ikarita/notes.txt";
    fresh.repo.write(file, "line1\nline2\nline3\n");
    fresh.commit("notes");
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.repo.write(file, "line1\nline2\nline3 THEIRS\n");
    fresh.commit("side");
    fresh.git(&["checkout", "-q", "main"]);
    fresh.repo.write(file, "line1 OURS\nline2\nline3\n");
    fresh.commit("main");
    fresh
}

/// Only `alpha.1` is left (the binary of the setting is gone): the driver
/// does the normal text merge of git, so both changes stay.
#[test]
fn with_only_an_older_tool_the_driver_does_the_normal_merge() {
    let fresh = notes();
    let path = alpha_first(&fresh);
    fs::remove_file(fresh.repo.folder().join("bin/ikarita")).expect("a delete");
    let ran = git_with(&fresh, &path, &["merge", "-q", "--no-edit", "side"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(alpha_calls(&fresh).contains("merge-driver"), "{ran:?}");
    assert_eq!(
        fresh.repo.read("docs/ikarita/notes.txt"),
        "line1 OURS\nline2\nline3 THEIRS\n"
    );
    // The driver hides the usage error of the older tool.
    assert!(
        !ran.stderr.contains("command 'merge-driver'"),
        "{}",
        ran.stderr
    );
}

/// A conflict that the tool reports (exit 1) is the result: the driver
/// does not merge the file a second time, so it has one set of markers.
#[test]
fn a_conflict_of_the_tool_is_not_merged_again() {
    let fresh = Fresh::new();
    let file = "docs/ikarita/notes.txt";
    fresh.repo.write(file, "line1\nline2\nline3\n");
    fresh.commit("notes");
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.repo.write(file, "line1\nline2 THEIRS\nline3\n");
    fresh.commit("side");
    fresh.git(&["checkout", "-q", "main"]);
    fresh.repo.write(file, "line1\nline2 OURS\nline3\n");
    fresh.commit("main");
    let path = alpha_first(&fresh);
    let ran = git_with(&fresh, &path, &["merge", "-q", "--no-edit", "side"]);
    assert_ne!(ran.code, Some(0), "{ran:?}");
    let text = fresh.repo.read(file);
    assert_eq!(
        text,
        "line1\n<<<<<<< current\nline2 OURS\n=======\nline2 THEIRS\n>>>>>>> other\nline3\n"
    );
}
