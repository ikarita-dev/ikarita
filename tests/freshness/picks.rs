//! The rows of the table of git events of 11a for `cherry-pick`,
//! `revert`, a sequence of commits, `rebase` and `stash` (D120).

use super::support::{Fresh, line_with};

/// A branch `side` with two commits that each add a module, and `main`
/// with a commit that adds a module of the binary and a commit of notes.
fn two_branches() -> Fresh {
    let fresh = Fresh::new();
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "-m", "alpha"]);
    fresh.add_module("beta");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "-m", "beta"]);
    fresh.git(&["checkout", "-q", "main"]);
    fresh.add_bin_module("gamma");
    fresh.commit("gamma");
    fresh.repo.write("notes.txt", "main\n");
    fresh.commit("notes");
    fresh
}

#[test]
fn one_cherry_pick_is_replaced() {
    let fresh = two_branches();
    let ran = fresh.git_ran(&["cherry-pick", "side~1"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    line_with(&ran.stderr, "ikarita: the map was added to the commit ");
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
    assert_eq!(fresh.git(&["log", "-1", "--format=%s"]), "alpha\n");
    // The reflog names the replaced commit and the commit that undoes
    // the pick (11e).
    assert_eq!(
        fresh.git(&["reflog", "-1", "--format=%gs"]),
        format!(
            "ikarita: add the map to the commit {}; to undo the commit, reset to {}\n",
            &fresh.rev("HEAD@{1}")[..12],
            &fresh.rev("HEAD@{2}")[..12]
        )
    );
}

#[test]
fn one_revert_is_replaced() {
    let fresh = Fresh::new();
    fresh.add_module("alpha");
    fresh.commit("alpha");
    // A later commit changes the same pages: the revert keeps them
    // (the merge driver), so the map of the revert must be made again.
    fresh.add_bin_module("beta");
    fresh.commit("beta");
    let ran = fresh.git_ran(&["revert", "--no-edit", "HEAD~1"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    line_with(&ran.stderr, "ikarita: the map was added to the commit ");
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
}

#[test]
fn a_cherry_pick_with_a_conflict_then_continue() {
    let fresh = two_branches();
    fresh.git(&["checkout", "-q", "-b", "picked", "side~1"]);
    fresh.repo.write("notes.txt", "picked\n");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "-m", "picked notes"]);
    assert_ne!(fresh.git_ran(&["cherry-pick", "main"]).code, Some(0));
    fresh.repo.write("notes.txt", "both\n");
    fresh.git(&["add", "notes.txt"]);
    let output = fresh
        .git_command(fresh.root(), &["cherry-pick", "--continue"])
        .env("GIT_EDITOR", "true")
        .output()
        .expect("git runs");
    assert!(output.status.success(), "{output:?}");
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
}

#[test]
fn several_cherry_picks_and_a_rebase_are_left_to_the_guard() {
    let fresh = two_branches();
    let before = fresh.rev("HEAD");
    let ran = fresh.git_ran(&["cherry-pick", "side~1", "side"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(!ran.stderr.contains("was added"), "{}", ran.stderr);
    assert!(!fresh.right("HEAD"));
    fresh.git(&["reset", "-q", "--hard", &before]);
    fresh.git(&["checkout", "-q", "side"]);
    let ran = fresh.git_ran(&["rebase", "-q", "main"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(!ran.stderr.contains("was added"), "{}", ran.stderr);
    assert!(!fresh.right("HEAD"));
    // The repair: `ikarita map` and a commit (D68).
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "-m", "the map"]);
    assert!(fresh.right("HEAD"));
}

#[test]
fn stash_runs_no_hook() {
    let fresh = Fresh::new();
    fresh.add_module("alpha");
    let head = fresh.rev("HEAD");
    let ran = fresh.git_ran(&["stash", "-u", "-q"]);
    assert_eq!(ran.code, Some(0));
    assert_eq!(ran.stderr, "");
    assert_eq!(fresh.rev("HEAD"), head);
    fresh.git(&["stash", "pop", "-q"]);
    assert!(
        !fresh
            .root()
            .join("docs/ikarita/crate/shop-notes/alpha.md")
            .exists()
    );
}
