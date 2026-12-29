//! The views that stay, and the ones that can go (D84).

use std::fs;

use super::{VERSION, check};
use crate::test_repo::TestRepo;

const VIEWS: &str = "share-service/assets/v";

/// The views of two released versions, each with its tag, and of one
/// version that was never published.
fn repo() -> TestRepo {
    let repo = TestRepo::new();
    for version in ["0.0.1", "0.0.2"] {
        repo.write(&format!("{VIEWS}/{version}/view.js"), version);
        repo.track_all();
        repo.commit();
        repo.git_output(&["tag", &format!("v{version}")]);
    }
    repo.write(&format!("{VIEWS}/0.0.3/view.js"), "0.0.3");
    repo.track_all();
    repo.commit();
    repo
}

fn remove(repo: &TestRepo, version: &str) {
    fs::remove_dir_all(repo.root().join(VIEWS).join(version)).expect("removed");
}

fn findings(repo: &TestRepo) -> Vec<String> {
    check(repo.root(), &repo.env()).expect("checked")
}

#[test]
fn a_view_with_no_tag_that_is_not_of_this_build_must_go() {
    let repo = repo();
    let found = findings(&repo);
    assert_eq!(found.len(), 1, "{found:?}");
    let start =
        format!("{VIEWS}/0.0.3 has no tag v0.0.3 and is not the view of this build ({VERSION})");
    assert!(found[0].starts_with(&start), "{found:?}");
    remove(&repo, "0.0.3");
    assert_eq!(findings(&repo), Vec::<String>::new());
}

/// Also when the removal is in an old commit.
#[test]
fn a_released_view_is_never_removed() {
    let repo = repo();
    for version in ["0.0.1", "0.0.3"] {
        remove(&repo, version);
    }
    repo.track_all();
    repo.commit();
    repo.commit();
    let found = findings(&repo);
    assert_eq!(found.len(), 1, "{found:?}");
    let start = format!("{VIEWS}/0.0.1 was removed: the view of the tag v0.0.1 is released");
    assert!(found[0].starts_with(&start), "{found:?}");
}

#[test]
fn a_released_view_never_changes() {
    let repo = repo();
    remove(&repo, "0.0.3");
    repo.write(&format!("{VIEWS}/0.0.1/view.js"), "changed");
    repo.write(&format!("{VIEWS}/0.0.2/extra.js"), "extra");
    let found = findings(&repo);
    assert_eq!(found.len(), 2, "{found:?}");
    for (version, line) in ["0.0.1", "0.0.2"].iter().zip(&found) {
        let start = format!("{VIEWS}/{version} is not the view of the tag v{version}");
        assert!(line.starts_with(&start), "{line}");
    }
}

/// The view of this build, before its tag, has the bytes that the task writes.
#[test]
fn the_view_of_this_build_is_compared_before_its_tag() {
    let repo = repo();
    remove(&repo, "0.0.3");
    repo.write(&format!("{VIEWS}/{VERSION}/view.js"), "old");
    let sources = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../share-service/site");
    super::super::tests::copy_folder(&sources, &repo.root().join("share-service/site"));
    let line = format!("{VIEWS}/{VERSION}/view.js: not the bytes of the view of this build");
    let found = findings(&repo);
    assert!(found.contains(&line), "{found:?}");
}

#[test]
fn a_clone_with_no_tag_says_so() {
    let repo = repo();
    for tag in ["v0.0.1", "v0.0.2"] {
        repo.git_output(&["tag", "--delete", tag]);
    }
    let found = findings(&repo);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("git fetch --tags"), "{found:?}");
}
