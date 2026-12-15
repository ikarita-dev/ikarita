//! The calls for the links to the code and the date of `HEAD` (12e, 14a),
//! in temporary repositories with the isolated setting of 16b.

use crate::history_tests::{commit, empty, git};
use crate::tests::{Folder, setup};

#[test]
fn the_committer_time_is_not_the_author_time() {
    let folder = Folder::new();
    let repo = empty(&folder);
    // The author time is 1970; the committer time is the time of the run.
    let first = commit(&repo, "a.rs", "a\n", 1_000);
    let git = git(&folder.0);
    assert_eq!(git.author_time(&repo, &first), Ok(1_000));
    let time = git.committer_time(&repo, &first).expect("a time");
    assert!(time > 1_700_000_000, "{time}");
    // A name that is not a full commit makes no call.
    assert!(git.committer_time(&repo, "HEAD").is_err());
    assert!(git.committer_time(&repo, "--output=x").is_err());
    assert!(!repo.join("x").exists());
}

#[test]
fn the_address_of_origin_is_none_without_that_remote() {
    let folder = Folder::new();
    let repo = empty(&folder);
    commit(&repo, "a.rs", "a\n", 1_000);
    let git = git(&folder.0);
    assert_eq!(git.origin_address(&repo), Ok(None));
    setup(
        &repo,
        &["remote", "add", "upstream", "https://github.com/o/u.git"],
    );
    assert_eq!(git.origin_address(&repo), Ok(None));
    setup(
        &repo,
        &["remote", "add", "origin", "git@github.com:o/n.git"],
    );
    assert_eq!(
        git.origin_address(&repo),
        Ok(Some("git@github.com:o/n.git".to_owned()))
    );
}

#[test]
fn a_branch_of_origin_contains_the_commit_or_not() {
    let folder = Folder::new();
    let repo = empty(&folder);
    let first = commit(&repo, "a.rs", "a\n", 1_000);
    let git = git(&folder.0);
    assert_eq!(git.origin_contains(&repo, &first), Ok(false));
    setup(&repo, &["update-ref", "refs/remotes/origin/main", &first]);
    assert_eq!(git.origin_contains(&repo, &first), Ok(true));
    let second = commit(&repo, "a.rs", "b\n", 2_000);
    assert_eq!(git.origin_contains(&repo, &second), Ok(false));
    // Only the branches of `origin`: a remote whose name starts with
    // `origin` and a local branch do not count.
    setup(&repo, &["update-ref", "refs/remotes/origin2/main", &second]);
    setup(&repo, &["update-ref", "refs/heads/other", &second]);
    assert_eq!(git.origin_contains(&repo, &second), Ok(false));
    setup(
        &repo,
        &["update-ref", "refs/remotes/origin/feature/x", &second],
    );
    assert_eq!(git.origin_contains(&repo, &second), Ok(true));
    assert!(git.origin_contains(&repo, "HEAD").is_err());
}
