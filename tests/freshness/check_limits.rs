//! The limits of the check of the hooks (11b; audit of M2, findings 14,
//! 15 and 16): a FIFO is never read and makes no wait, a comment is not
//! the line, the other files of lefthook count, and the old line with no
//! guard for a missing `ikarita` still warns, while the guarded line
//! says when `ikarita` is not found.

use std::fs;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::support::{Fresh, hook_line as line, write_script};
use crate::harness::Ran;

const EVENTS: [&str; 4] = [
    "pre-commit",
    "pre-merge-commit",
    "post-commit",
    "post-merge",
];

/// The line of the merge setting: the first run after the hooks call the
/// tool sets it (11b, step 4; audit of M2, finding 4).
const SET: &str = "ikarita: set the merge driver \"ikarita\" in the git setting of this clone.\n";

/// A mapped repository whose hooks are in a folder of `core.hooksPath`.
fn with_hooks_path(path: &str) -> Fresh {
    let fresh = Fresh::bare();
    fresh.git(&["config", "core.hooksPath", path]);
    fs::create_dir_all(fresh.root().join(path)).expect("a folder");
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    fresh.commit("map");
    fresh
}

/// A husky layout: each hook of `.husky/_` runs `.husky/<event>`.
fn husky() -> Fresh {
    let fresh = with_hooks_path(".husky/_");
    for event in EVENTS {
        write_script(
            &fresh.root().join(".husky/_").join(event),
            "sh -e \"$(dirname \"$0\")/../$(basename \"$0\")\" \"$@\"",
        );
    }
    fresh
}

/// Runs `ikarita check`; a run longer than 20 seconds is killed and fails.
fn check_limited(fresh: &Fresh) -> Ran {
    limited(fresh, "check")
}

/// Runs `ikarita hooks`, which prints the line to add for each event
/// (D188), with the same limit.
fn hooks_limited(fresh: &Fresh) -> Ran {
    limited(fresh, "hooks")
}

/// Runs the command; a run longer than 20 seconds is killed and fails.
fn limited(fresh: &Fresh, command: &str) -> Ran {
    let mut child = Command::new(crate::harness::BINARY)
        .env_clear()
        .envs(
            fresh
                .git_command(fresh.root(), &[])
                .get_envs()
                .filter_map(|(k, v)| Some((k.to_owned(), v?.to_owned()))),
        )
        .current_dir(fresh.root())
        .arg(command)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs");
    let start = Instant::now();
    while child.try_wait().expect("a status").is_none() {
        if start.elapsed() > Duration::from_secs(20) {
            let _ = child.kill();
            panic!("the check did not stop in 20 seconds");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    crate::harness::ran(child.wait_with_output().expect("the output"))
}

fn mkfifo(path: &std::path::Path) {
    let made = Command::new("mkfifo")
        .arg(path)
        .status()
        .expect("mkfifo runs");
    assert!(made.success());
}

#[test]
fn a_fifo_as_a_hook_or_a_file_of_a_manager_makes_no_wait() {
    let fresh = husky();
    mkfifo(&fresh.root().join(".husky/pre-commit"));
    let ran = hooks_limited(&fresh);
    assert!(
        ran.stderr
            .contains("git hook pre-commit does not run ikarita"),
        "{}",
        ran.stderr
    );
    let fresh = with_hooks_path(".githooks");
    mkfifo(&fresh.root().join(".githooks/pre-commit"));
    let ran = hooks_limited(&fresh);
    assert!(
        ran.stderr
            .contains("Add this line to .githooks/pre-commit:"),
        "{}",
        ran.stderr
    );
}

#[test]
fn a_comment_is_not_the_line() {
    let fresh = husky();
    for event in EVENTS {
        fresh.repo.write(
            &format!(".husky/{event}"),
            &format!("# TODO: {} is disabled\n  # {}\n", line(event), line(event)),
        );
    }
    assert_eq!(
        hooks_limited(&fresh)
            .stderr
            .matches("does not run ikarita")
            .count(),
        4
    );
    for event in EVENTS {
        fresh
            .repo
            .write(&format!(".husky/{event}"), &format!("  {}\n", line(event)));
    }
    assert_eq!(check_limited(&fresh).stderr, SET);
    assert_eq!(check_limited(&fresh).stderr, "");
}

#[test]
fn the_local_and_the_other_files_of_lefthook_count() {
    for name in [
        "lefthook-local.yml",
        ".config/lefthook.yml",
        ".lefthook.toml",
        "lefthook.json",
    ] {
        let fresh = with_hooks_path(".githooks");
        for event in EVENTS {
            write_script(
                &fresh.root().join(".githooks").join(event),
                &format!("call_lefthook()\n{{\n  true\n}}\ncall_lefthook run \"{event}\" \"$@\""),
            );
        }
        let lines: String = EVENTS
            .iter()
            .map(|event| {
                format!(
                    "{event}:\n  commands:\n    map:\n      run: {}\n",
                    line(event)
                )
            })
            .collect();
        fresh.repo.write(name, &lines);
        assert_eq!(check_limited(&fresh).stderr, SET, "{name}");
        assert_eq!(check_limited(&fresh).stderr, "", "{name}");
    }
}

#[test]
fn the_old_line_warns_and_the_guarded_line_says_when_ikarita_is_missing() {
    let fresh = husky();
    for event in EVENTS {
        fresh.repo.write(
            &format!(".husky/{event}"),
            &format!("ikarita hook {event} \"$@\" || true\n"),
        );
    }
    let ran = hooks_limited(&fresh);
    assert_eq!(ran.stderr.matches("does not run ikarita").count(), 4);
    for event in EVENTS {
        fresh
            .repo
            .write(&format!(".husky/{event}"), &format!("{}\n", line(event)));
    }
    assert_eq!(check_limited(&fresh).stderr, SET);
    assert_eq!(check_limited(&fresh).stderr, "");
    // A commit with no `ikarita` on the `PATH` says so, and passes.
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    let path = crate::harness::path_without_tool();
    let output = fresh
        .git_command(fresh.root(), &["commit", "-q", "-m", "alpha"])
        .env("PATH", path)
        .output()
        .expect("git runs");
    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    // One line for the commit: only pre-commit prints it, as hook
    // script 4 (audit of M2, finding 19).
    assert_eq!(
        stderr
            .matches("ikarita: the map was not updated: the command \"ikarita\" was not found in your PATH")
            .count(),
        1,
        "{stderr}"
    );
}
