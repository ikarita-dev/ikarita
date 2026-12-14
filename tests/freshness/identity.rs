//! The identity of the committer when the hook replaces a commit (11a,
//! "Replacing HEAD with a tree", "The start of each event"): the hook keeps
//! the environment that git gave it, so `git commit-tree` sees the identity
//! that git used for the commit, wherever the person gave it. With no
//! identity, git makes no commit, so the hook has nothing to replace.
//!
//! Each test removes the identity of the harness and sets
//! `user.useConfigOnly`, so that git never guesses an identity from the
//! name of the user and of the computer that runs the test.

use std::process::Command;

use super::support::{Fresh, line_with};
use crate::harness::{Ran, ran};

/// The variables of the identity that the harness sets.
const IDENTITY: [&str; 4] = [
    "GIT_AUTHOR_NAME",
    "GIT_AUTHOR_EMAIL",
    "GIT_COMMITTER_NAME",
    "GIT_COMMITTER_EMAIL",
];

/// A branch `side` with a commit that adds a module, and `main` with a
/// commit that adds a module of the binary.
fn two_branches() -> Fresh {
    let fresh = Fresh::new();
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.add_module("alpha");
    fresh.commit("alpha");
    fresh.git(&["checkout", "-q", "main"]);
    fresh.add_bin_module("beta");
    fresh.commit("beta");
    fresh
}

/// Git in the root with no identity in the environment and no guessed
/// identity; `config` goes first on the command line (`git -c …`).
fn without_identity(fresh: &Fresh, config: &[&str], args: &[&str]) -> Command {
    let mut all = vec!["-c", "user.useConfigOnly=true"];
    for item in config {
        all.extend(["-c", item]);
    }
    all.extend(args);
    let mut command = fresh.git_command(fresh.root(), &all);
    for key in IDENTITY {
        command.env_remove(key);
    }
    command
}

fn run(command: &mut Command) -> Ran {
    ran(command.output().expect("git runs"))
}

/// The commit was replaced, its map is right, and its committer is `who`.
fn replaced_by(fresh: &Fresh, ran: &Ran, who: &str) {
    assert_eq!(ran.code, Some(0), "{ran:?}");
    line_with(&ran.stderr, "ikarita: the map was added to the commit ");
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
    assert_eq!(fresh.git(&["log", "-1", "--format=%cn <%ce>"]).trim(), who);
}

const BY_CONFIG: [&str; 2] = ["user.name=Config Person", "user.email=config@example.com"];

#[test]
fn a_cherry_pick_with_the_identity_of_git_c_is_replaced() {
    let fresh = two_branches();
    let ran = run(&mut without_identity(
        &fresh,
        &BY_CONFIG,
        &["cherry-pick", "side"],
    ));
    replaced_by(&fresh, &ran, "Config Person <config@example.com>");
    // The author stays the author of the picked commit.
    assert_eq!(
        fresh.git(&["log", "-1", "--format=%an <%ae>"]),
        fresh.git(&["log", "-1", "--format=%an <%ae>", "side"])
    );
}

#[test]
fn a_merge_with_the_identity_of_git_c_is_replaced() {
    let fresh = two_branches();
    let ran = run(&mut without_identity(
        &fresh,
        &BY_CONFIG,
        &["merge", "-q", "--no-edit", "side"],
    ));
    replaced_by(&fresh, &ran, "Config Person <config@example.com>");
    assert_eq!(
        fresh.git(&["log", "-1", "--format=%an <%ae>"]).trim(),
        "Config Person <config@example.com>"
    );
}

#[test]
fn a_cherry_pick_with_the_identity_of_the_variables_is_replaced() {
    let fresh = two_branches();
    let ran = run(without_identity(&fresh, &[], &["cherry-pick", "side"])
        .env("GIT_COMMITTER_NAME", "Variable Person")
        .env("GIT_COMMITTER_EMAIL", "variable@example.com"));
    replaced_by(&fresh, &ran, "Variable Person <variable@example.com>");
}

#[test]
fn with_no_identity_git_makes_no_commit_and_the_hook_replaces_nothing() {
    for args in [
        &["cherry-pick", "side"][..],
        &["merge", "-q", "--no-edit", "side"][..],
    ] {
        let fresh = two_branches();
        let head = fresh.rev("HEAD");
        let ran = run(&mut without_identity(&fresh, &[], args));
        assert_ne!(ran.code, Some(0), "{args:?}: {ran:?}");
        assert!(
            ran.stderr.contains("identity unknown"),
            "{args:?}: {}",
            ran.stderr
        );
        assert!(!ran.stderr.contains("ikarita:"), "{args:?}: {}", ran.stderr);
        assert_eq!(fresh.rev("HEAD"), head, "{args:?}");
    }
}
