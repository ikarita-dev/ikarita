use std::fs;

use super::{PACKAGE_TARGET, Step, package_target, remove_folder, steps};
use crate::test_repo::TestRepo;

#[test]
fn the_package_step_builds_in_the_given_target_folder_after_the_removal() {
    let steps = steps("target/package-check/7");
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
    assert_eq!(args[at + 1], "target/package-check/7");
}

#[test]
fn each_run_gets_a_new_subfolder_of_the_package_folder() {
    assert_eq!(PACKAGE_TARGET, "target/package-check");
    let first = package_target();
    std::thread::sleep(std::time::Duration::from_millis(1));
    let second = package_target();
    assert_ne!(first, second);
    for target in [&first, &second] {
        let name = target
            .strip_prefix("target/package-check/")
            .expect("a subfolder of target/package-check");
        assert!(
            !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_digit()),
            "{target}"
        );
    }
}

#[test]
fn the_removal_removes_the_folder_and_accepts_a_missing_folder() {
    let repo = TestRepo::new();
    let folder = repo.root().join("target/package-check");
    fs::create_dir_all(folder.join("1/debug")).expect("the folders");
    fs::write(folder.join("1/debug/old"), "old").expect("a file");
    remove_folder(repo.root(), "target/package-check").expect("the removal");
    assert!(!folder.exists());
    remove_folder(repo.root(), "target/package-check").expect("no folder is not an error");
}
