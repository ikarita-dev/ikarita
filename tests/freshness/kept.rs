//! The order of a kept hook and ikarita inside a hook script (11b, "The
//! hook scripts"): in `post-commit` and `post-merge` the kept hook sees
//! the replaced commit; the guard against a loop does not stop a commit
//! that a kept hook makes in another repository.

use std::fs;

use super::support::{Fresh, hook_file, line_with, write_script};

/// A branch `side` with a commit that adds a module, and `main` with a
/// commit that adds a module of the binary: a pick or a merge of `side`
/// changes the map.
fn two_branches(fresh: &Fresh) {
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.add_module("alpha");
    fresh.commit("alpha");
    fresh.git(&["checkout", "-q", "main"]);
    fresh.add_bin_module("beta");
    fresh.commit("beta");
}

/// Writes a kept hook of the event into `before-ikarita/`.
fn kept(fresh: &Fresh, event: &str, body: &str) {
    let folder = hook_file(fresh, "before-ikarita");
    write_script(&folder.join(event), body);
}

#[test]
fn a_kept_post_commit_hook_sees_the_replaced_commit() {
    let fresh = Fresh::new();
    two_branches(&fresh);
    let log = fresh.repo.folder().join("seen");
    kept(
        &fresh,
        "post-commit",
        &format!(
            "git notes add -f -m reviewed-by-hook HEAD\ngit rev-parse HEAD > '{}'",
            log.display()
        ),
    );
    let ran = fresh.git_ran(&["cherry-pick", "side"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(ran.stderr.contains("was added to the commit"), "{ran:?}");
    let head = fresh.rev("HEAD");
    assert_eq!(fs::read_to_string(&log).expect("a log").trim(), head);
    assert_eq!(fresh.git(&["notes", "show", "HEAD"]), "reviewed-by-hook\n");
    assert!(fresh.right("HEAD"));
}

#[test]
fn a_kept_post_merge_hook_pushes_the_replaced_merge() {
    let fresh = Fresh::new();
    two_branches(&fresh);
    let remote = fresh.repo.folder().join("remote.git");
    let remote_text = remote.to_string_lossy().into_owned();
    fresh.git(&["init", "-q", "--bare", &remote_text]);
    fresh.git(&["remote", "add", "origin", &remote_text]);
    fresh.git(&["push", "-q", "origin", "main"]);
    kept(&fresh, "post-merge", "git push -q origin HEAD:main");
    let ran = fresh.git_ran(&["merge", "-q", "--no-ff", "--no-edit", "side"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(ran.stderr.contains("was added to the commit"), "{ran:?}");
    let pushed = fresh.git(&["--git-dir", &remote_text, "rev-parse", "main"]);
    assert_eq!(pushed.trim(), fresh.rev("HEAD"));
    assert!(fresh.right("HEAD"));
}

#[test]
fn a_kept_pre_commit_hook_still_runs_before_ikarita() {
    let fresh = Fresh::new();
    let log = fresh.repo.folder().join("seen");
    // The kept hook records whether the map of the index is already new:
    // it must not be (ikarita runs after it).
    kept(
        &fresh,
        "pre-commit",
        &format!(
            "git diff --cached --quiet -- docs/ikarita && echo old >> '{}'",
            log.display()
        ),
    );
    fresh.add_module("alpha");
    fresh.commit("alpha");
    assert_eq!(fs::read_to_string(&log).expect("a log"), "old\n");
    assert!(fresh.right("HEAD"));
}

#[test]
fn a_commit_that_a_kept_hook_makes_in_another_repository_gets_its_map() {
    let outer = Fresh::new();
    let inner = Fresh::new();
    inner.add_module("alpha");
    inner.git(&["add", "-A"]);
    // The kept hook of `outer` commits in `inner`, as a tool that bumps a
    // submodule or another repository does.
    kept(
        &outer,
        "pre-commit",
        &format!(
            "unset GIT_INDEX_FILE GIT_DIR GIT_WORK_TREE GIT_PREFIX\ncd '{}' && git commit -q -m inner",
            inner.root().display()
        ),
    );
    outer.repo.write("notes.txt", "outer\n");
    outer.commit("notes");
    assert_eq!(inner.git(&["log", "-1", "--format=%s"]), "inner\n");
    assert!(inner.right("HEAD"));
    assert!(outer.right("HEAD"));
}

#[test]
fn the_setup_line_of_a_kept_post_hook_says_that_it_runs_after_ikarita() {
    let fresh = Fresh::bare();
    write_script(&hook_file(&fresh, "post-merge"), "true");
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        line_with(&ran.stderr, "kept the hook"),
        "ikarita: kept the hook post-merge that was there; it runs after ikarita, as before-ikarita/post-merge."
    );
}
