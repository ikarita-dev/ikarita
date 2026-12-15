use super::check;
use crate::test_repo::TestRepo;

fn findings(repo: &TestRepo) -> Vec<String> {
    check(repo.root(), &repo.env()).expect("the task runs")
}

#[test]
fn a_repository_with_no_mark_passes() {
    let repo = TestRepo::new();
    repo.write("Cargo.toml", "[package]\n");
    repo.write("notes/Cargo.toml.orig.txt", "a note\n");
    repo.write("testdata/deps/kit-1.0.0/Cargo.toml.orig", "[package]\n");
    repo.track_all();
    assert!(findings(&repo).is_empty());
}

#[test]
fn a_tracked_mark_in_any_folder_fails() {
    let repo = TestRepo::new();
    repo.write("Cargo.toml.orig", "[package]\n");
    repo.write("crates/a/Cargo.toml.orig", "[package]\n");
    repo.track_all();
    assert_eq!(
        findings(&repo),
        vec![
            "Cargo.toml.orig: git tracks this file, so each build of this folder is a release build (11c, D161); delete it".to_owned(),
            "crates/a/Cargo.toml.orig: git tracks this file, so each build of this folder is a release build (11c, D161); delete it".to_owned(),
        ]
    );
}

#[test]
fn an_untracked_mark_passes() {
    let repo = TestRepo::new();
    repo.write("Cargo.toml.orig", "[package]\n");
    assert!(findings(&repo).is_empty());
}
