//! A `PATH` with a folder that is relative, for example `node_modules/.bin`
//! (11b, D1082): a file of the repository with the name `ikarita` is there.
//! The hooks, the line of a hook manager, the merge driver and the texts of
//! an earlier version after the next map never run it, and the other hook
//! of the person keeps its `PATH`.

use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

use super::support::{Fresh, ONLY_ABSOLUTE, hook_file, hook_line, line_with, write_script};
use crate::harness::ran;

/// Relative folders, and an empty one, before the `PATH` of the tests.
fn relative(fresh: &Fresh) -> OsString {
    let mut path = OsString::from("node_modules/.bin:./tools::");
    path.push(fresh.path());
    path
}

/// The repository has its own `ikarita`, and other programs that a hook
/// uses. Each one leaves a mark.
fn plant(fresh: &Fresh) {
    for folder in ["node_modules/.bin", "tools", ""] {
        for name in ["ikarita", "dirname", "git"] {
            let program = fresh.root().join(folder).join(name);
            write_script(
                &program,
                &format!("echo {name} >> '{}'", mark(fresh).display()),
            );
        }
    }
    let text = "node_modules/\ntools/\n/ikarita\n/dirname\n/git\n";
    fs::write(fresh.root().join(".git/info/exclude"), text).expect("the exclude file");
}

fn mark(fresh: &Fresh) -> PathBuf {
    fresh.repo.folder().join("a-file-of-the-repository-ran")
}

/// Runs the git of the computer: the person starts it, so the test looks
/// for it with no relative folder.
fn git(fresh: &Fresh, args: &[&str]) {
    let program = ikarita_exec::find_program("git", Some(&fresh.path())).expect("git");
    let program = program.to_str().expect("a path");
    let mut command = fresh.program(program, fresh.root(), args);
    command.env("PATH", relative(fresh));
    let ran = ran(command.output().expect("git runs"));
    assert_eq!(ran.code, Some(0), "git {args:?}: {ran:?}");
}

/// A commit on two branches and their merge, which conflicts in the pages
/// of the map with no driver. The map is right, and nothing planted ran.
fn commits_and_merge(fresh: &Fresh) {
    plant(fresh);
    fresh.add_module("alpha");
    git(fresh, &["add", "-A"]);
    git(fresh, &["commit", "-q", "-m", "alpha"]);
    git(fresh, &["checkout", "-q", "-b", "side", "HEAD~1"]);
    fresh.add_bin_module("beta");
    git(fresh, &["add", "-A"]);
    git(fresh, &["commit", "-q", "-m", "beta"]);
    git(fresh, &["merge", "-q", "-m", "both", "-"]);
    let ran = fs::read_to_string(mark(fresh)).unwrap_or_default();
    assert_eq!(ran, "", "programs of the repository ran");
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
}

#[test]
fn the_hooks_and_the_driver_run_no_file_of_a_relative_folder() {
    commits_and_merge(&Fresh::new());
}

#[test]
fn the_shared_hooks_run_no_file_of_a_relative_folder() {
    let fresh = Fresh::bare();
    fresh.git(&["config", "core.hooksPath", "~/.githooks"]);
    fs::create_dir_all(fresh.repo.folder().join("home/.githooks")).expect("a folder");
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    assert_eq!(fresh.tool(&["hooks"]).code, Some(0));
    fresh.commit("map");
    commits_and_merge(&fresh);
}

/// The kept hook gets the `PATH` of the person, with its relative folders.
#[test]
fn the_other_hook_keeps_its_path() {
    let fresh = Fresh::bare();
    let seen = fresh.repo.folder().join("seen");
    write_script(
        &hook_file(&fresh, "pre-commit"),
        &format!("printf %s \"$PATH\" > '{}'", seen.display()),
    );
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    git(&fresh, &["add", "-A"]);
    git(&fresh, &["commit", "-q", "-m", "map"]);
    let seen = fs::read_to_string(seen).expect("the kept hook ran");
    assert!(seen.contains("node_modules/.bin:./tools::"), "{seen}");
}

/// The hooks and the driver of 0.1.0-alpha.45 get the new text at the next
/// map, also when the map does not change.
#[test]
fn the_next_map_writes_the_earlier_hooks_and_driver_again() {
    let fresh = Fresh::new();
    let events = [
        "pre-commit",
        "pre-merge-commit",
        "post-commit",
        "post-merge",
    ];
    for event in events {
        let file = hook_file(&fresh, event);
        let new = fs::read_to_string(&file).expect("a hook");
        let old = new
            .replace("(hook script 6)", "(hook script 5)")
            .replace(&format!("(\n{ONLY_ABSOLUTE}\n"), "")
            .replace("fi\n)\n", "fi\n")
            .replace("here=\"${0%/*}\"\n[ \"$here\" = \"$0\" ] && here=.\n", "")
            .replace("$here/", "$(dirname \"$0\")/");
        assert_ne!(new, old);
        fs::write(&file, old).expect("a hook");
    }
    let driver = fresh.git(&["config", "--local", "merge.ikarita.driver"]);
    let old = driver
        .trim_end()
        .strip_prefix(&format!("{ONLY_ABSOLUTE}; "));
    let old = old.expect("the new driver").to_owned();
    fresh.git(&["config", "--local", "merge.ikarita.driver", &old]);
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    for event in events {
        let text = fs::read_to_string(hook_file(&fresh, event)).expect("a hook");
        assert!(text.contains("(hook script 6)"), "{text}");
    }
    let now = fresh.git(&["config", "--local", "merge.ikarita.driver"]);
    assert_eq!(now, driver);
    commits_and_merge(&fresh);
}

/// husky: each hook of git runs the file of the person, with `line`.
fn husky(line: impl Fn(&str) -> String) -> Fresh {
    let fresh = Fresh::bare();
    fresh.git(&["config", "core.hooksPath", ".husky/_"]);
    for event in [
        "pre-commit",
        "pre-merge-commit",
        "post-commit",
        "post-merge",
    ] {
        let body = format!("sh \"${{0%/*}}/../{event}\" \"$@\"");
        write_script(&fresh.root().join(".husky/_").join(event), &body);
        let text = format!("{}\n", line(event));
        fresh.repo.write(&format!(".husky/{event}"), &text);
    }
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    fresh.commit("map");
    fresh
}

#[test]
fn the_line_of_a_hook_manager_runs_no_file_of_a_relative_folder() {
    commits_and_merge(&husky(hook_line));
}

/// The line of 0.1.0-alpha.45 still calls the tool, so the map says
/// nothing; `ikarita hooks` gives the line to put in its place.
#[test]
fn the_command_hooks_gives_the_new_line_for_an_earlier_one() {
    let earlier = |event: &str| {
        let line = hook_line(event);
        let line = line.strip_prefix(&format!("({ONLY_ABSOLUTE}; "));
        line.expect("the start").trim_end_matches(')').to_owned()
    };
    let fresh = husky(earlier);
    let map = fresh.tool(&["map"]);
    assert_eq!((map.code, map.stderr.as_str()), (Some(0), ""));
    let hooks = fresh.tool(&["hooks"]);
    assert_eq!(hooks.code, Some(0), "{hooks:?}");
    let line = line_with(
        &hooks.stderr,
        "the git hook post-merge has the line of an earlier version in .husky/post-merge.",
    );
    assert!(line.ends_with(&hook_line("post-merge")), "{line}");
    assert_eq!(hooks.stderr.lines().count(), 4, "{hooks:?}");
    let hooks = husky(hook_line).tool(&["hooks"]);
    assert_eq!((hooks.code, hooks.stderr.as_str()), (Some(0), ""));
}
