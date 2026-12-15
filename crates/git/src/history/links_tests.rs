//! The calls for the links to the code (12e),
//! in temporary repositories with the isolated setting of 16b.

use crate::history_tests::{commit, empty, git};
use crate::tests::{Folder, setup};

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
