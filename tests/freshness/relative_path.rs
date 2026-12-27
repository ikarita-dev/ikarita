//! A `PATH` with a folder of the repository (11b, D1082): a relative one, or
//! an absolute one, as `npm run` adds `<repository>/node_modules/.bin`. A file
//! of the repository with the name `ikarita` is there.
//! The hooks, the line of a hook manager, the merge driver and the texts of
//! an earlier version after the next map never run it, and the other hook
//! of the person keeps its `PATH`.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use super::support::{Fresh, ONLY_OUTSIDE, hook_file, hook_line, line_with, write_script};
use crate::harness::ran;

/// Folders of the repository before the `PATH` of the tests: relative ones,
/// an empty one, absolute ones, and one through a link.
fn of_repository(fresh: &Fresh) -> OsString {
    let root = fresh.root().display();
    let link = fresh.repo.folder().join("link").display().to_string();
    let mut path = OsString::from(format!(
        "node_modules/.bin:./tools::{root}/node_modules/.bin:{root}:{link}/.bin:"
    ));
    path.push(fresh.path());
    path
}

/// The repository has its own `ikarita`, and other programs that a hook
/// uses. Each one leaves a mark.
fn plant(fresh: &Fresh) {
    for folder in ["node_modules/.bin", "tools", ""] {
        for name in ["ikarita", "dirname", "git", "go", "open", "xdg-open"] {
            let program = fresh.root().join(folder).join(name);
            write_script(
                &program,
                &format!("echo {name} >> '{}'", mark(fresh).display()),
            );
        }
    }
    let link = fresh.repo.folder().join("link");
    std::os::unix::fs::symlink(fresh.root().join("node_modules"), link).expect("a link");
    let text = "node_modules/\ntools/\n/ikarita\n/dirname\n/git\n/go\n/open\n/xdg-open\n";
    fs::write(fresh.root().join(".git/info/exclude"), text).expect("the exclude file");
}

fn mark(fresh: &Fresh) -> PathBuf {
    fresh.repo.folder().join("a-file-of-the-repository-ran")
}

/// Runs the git of the computer: the person starts it, so the test looks
/// for it with no folder of the repository.
fn git(fresh: &Fresh, args: &[&str]) {
    git_in(fresh, fresh.root(), args);
}

fn git_in(fresh: &Fresh, folder: &Path, args: &[&str]) {
    let program = ikarita_exec::find_program("git", Some(&fresh.path())).expect("git");
    let program = program.to_str().expect("a path");
    let mut command = fresh.program(program, folder, args);
    command.env("PATH", of_repository(fresh));
    let ran = ran(command.output().expect("git runs"));
    assert_eq!(ran.code, Some(0), "git {args:?}: {ran:?}");
}

fn nothing_planted_ran(fresh: &Fresh) {
    let ran = fs::read_to_string(mark(fresh)).unwrap_or_default();
    assert_eq!(ran, "", "programs of the repository ran");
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
    nothing_planted_ran(fresh);
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
}

#[test]
fn the_hooks_and_the_driver_run_no_file_of_the_repository() {
    commits_and_merge(&Fresh::new());
}

/// In a linked worktree, the folders of the main working folder are folders of
/// the repository too: `npm run` adds the ones above the current folder.
#[test]
fn a_linked_worktree_runs_no_file_of_the_main_folder() {
    let fresh = Fresh::new();
    plant(&fresh);
    let second = fresh.root().join("node_modules/second");
    let second_text = second.display().to_string();
    git(&fresh, &["worktree", "add", "-q", "-b", "a", &second_text]);
    let commit = |folder: &Path, word: &str| {
        fs::write(folder.join("src/lib.rs"), format!("//! {word}.\n")).expect("a file");
        git_in(&fresh, folder, &["commit", "-qam", word]);
    };
    commit(fresh.root(), "main");
    fs::write(second.join("src/other.rs"), "//! Other.\n").expect("a file");
    git_in(&fresh, &second, &["add", "-A"]);
    git_in(&fresh, &second, &["commit", "-qm", "other"]);
    let main = fresh.git(&["rev-parse", "HEAD"]);
    git_in(&fresh, &second, &["merge", "-q", "-m", "both", main.trim()]);
    nothing_planted_ran(&fresh);
    assert!(fresh.right("a"));
}

/// The commands that a person runs with `npm run` find no `git` and no
/// program of the browser in the repository.
#[test]
fn a_command_runs_no_file_of_the_repository() {
    let fresh = Fresh::new();
    plant(&fresh);
    let out = fresh.repo.folder().join("page.html").display().to_string();
    for args in [
        &["map"][..],
        &["check"],
        &["open", "--out", &out],
        &["open"],
        &["describe", "--stale"],
        &["comment", "--since", "HEAD"],
    ] {
        let mut command = fresh.program(env!("CARGO_BIN_EXE_ikarita"), fresh.root(), args);
        command.env("PATH", of_repository(&fresh));
        let ran = ran(command.output().expect("the tool runs"));
        assert_eq!(ran.code, Some(0), "{args:?}: {ran:?}");
        nothing_planted_ran(&fresh);
    }
}

#[test]
fn the_shared_hooks_run_no_file_of_the_repository() {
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
            .replace(&format!("(\n{ONLY_OUTSIDE}\n"), "")
            .replace("fi\n)\n", "fi\n")
            .replace("here=\"${0%/*}\"\n[ \"$here\" = \"$0\" ] && here=.\n", "")
            .replace("$here/", "$(dirname \"$0\")/");
        assert_ne!(new, old);
        fs::write(&file, old).expect("a hook");
    }
    let driver = fresh.git(&["config", "--local", "merge.ikarita.driver"]);
    let old = driver.trim_end().strip_prefix(&format!("{ONLY_OUTSIDE}; "));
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
fn the_line_of_a_hook_manager_runs_no_file_of_the_repository() {
    commits_and_merge(&husky(hook_line));
}

/// The line of 0.1.0-alpha.45 still calls the tool, so the map says
/// nothing; `ikarita hooks` gives the line to put in its place.
#[test]
fn the_command_hooks_gives_the_new_line_for_an_earlier_one() {
    let earlier = |event: &str| {
        let line = hook_line(event);
        let line = line.strip_prefix(&format!("({ONLY_OUTSIDE}; "));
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

/// A person sees `go` or `git` in the `PATH`: the message says why it does not
/// run, and not that it was not found.
#[test]
fn the_message_names_a_program_that_is_only_in_the_repository() {
    let fresh = Fresh::of("example-shop");
    plant(&fresh);
    let bin = env!("CARGO_BIN_EXE_ikarita");
    let run = |path: OsString| {
        let mut command = fresh.program(bin, fresh.root(), &["map", "--dry-run"]);
        ran(command.env("PATH", path).output().expect("the tool runs"))
    };
    let planted = fresh.root().join("node_modules/.bin").into_os_string();
    let git = run(planted.clone());
    assert_eq!(git.code, Some(2));
    assert_eq!(
        git.stderr,
        "ikarita: the command \"git\" is only in a folder of this repository: ikarita runs no program from there. Install git 2.31 or later outside of this repository, then run the command again.\n"
    );
    // A folder with only the git of the computer, and no go.
    let only_git = fresh.repo.folder().join("only-git");
    fs::create_dir_all(&only_git).expect("a folder");
    let program = ikarita_exec::find_program("git", Some(&fresh.path())).expect("git");
    std::os::unix::fs::symlink(program, only_git.join("git")).expect("a link");
    let mut path = planted;
    path.push(":");
    path.push(only_git);
    let go = run(path);
    assert_eq!(go.code, Some(0), "{go:?}");
    let line = line_with(
        &go.stderr,
        "go.mod needs go, and the command \"go\" is only",
    );
    assert!(line.contains("in a folder of this repository: ikarita runs no program from there. "));
    nothing_planted_ran(&fresh);
}
