use std::fs;

use super::{PACKAGE_TARGET, Step, remove_folder, steps};
use crate::test_repo::TestRepo;

#[test]
fn the_package_step_builds_in_its_own_target_folder_that_is_removed_first() {
    let steps = steps();
    let package = steps
        .iter()
        .position(|step| matches!(step, Step::Cargo(args) if args[0] == "package"))
        .expect("the package step");
    assert!(
        matches!(steps[package - 1], Step::Remove(PACKAGE_TARGET)),
        "the folder is removed just before the package step"
    );
    let Step::Cargo(args) = &steps[package] else {
        unreachable!()
    };
    let at = args
        .iter()
        .position(|arg| arg == "--target-dir")
        .expect("--target-dir");
    assert_eq!(args[at + 1], PACKAGE_TARGET);
    assert_eq!(PACKAGE_TARGET, "target/package-check");
}

#[test]
fn the_removal_removes_the_folder_and_accepts_a_missing_folder() {
    let repo = TestRepo::new();
    let folder = repo.root().join("target/package-check");
    fs::create_dir_all(folder.join("debug")).expect("the folders");
    fs::write(folder.join("debug/old"), "old").expect("a file");
    remove_folder(repo.root(), "target/package-check").expect("the removal");
    assert!(!folder.exists());
    remove_folder(repo.root(), "target/package-check").expect("no folder is not an error");
}
