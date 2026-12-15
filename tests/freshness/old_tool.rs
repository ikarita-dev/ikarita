//! An older `ikarita` first on the `PATH` (11b, "The hook scripts" and
//! "The driver command"; audit of M3, new minor point): the published
//! 0.1.0-alpha.1 has only `map` and `check`, so `hook` and
//! `merge-driver` give it a usage error (exit 2). The hook scripts and the
//! driver then run the binary that wrote them, else (the driver) the
//! normal text merge of git; a real result of the tool is never run again.

use std::ffi::OsString;
use std::fs;

use super::support::{Fresh, write_script};
use crate::harness::{Ran, ran};

/// A fake `ikarita` that answers each command as 0.1.0-alpha.1 answers an
/// unknown command, in the folder `old/`. Gives the `PATH` with `old/`
/// first, then the `PATH` of the tests.
fn alpha_first(fresh: &Fresh) -> OsString {
    let old = fresh.repo.folder().join("old");
    write_script(
        &old.join("ikarita"),
        "echo \"ikarita: unknown command '$1'\" >&2\n\
         echo \"$1\" >> \"$(dirname \"$0\")/calls\"\n\
         exit 2",
    );
    let mut path = old.into_os_string();
    path.push(":");
    path.push(fresh.path());
    path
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
    assert!(alpha_calls(&fresh).contains("hook"), "{ran:?}");
    assert!(fresh.right("HEAD"), "{ran:?}");
    assert_eq!(fresh.status(), "");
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
    // The driver hides the usage error of the older tool; its hooks do not.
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
