use std::fs;

use super::{PACKAGE_TARGET, Step, linux, package_target, remove_folder, steps};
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

#[test]
fn a_mac_runs_the_clippy_of_the_ci_for_linux_too() {
    let steps = steps("target/package-check/7");
    let Step::Cargo(clippy) = &steps[1] else {
        panic!("the second step is clippy");
    };
    let own = "clippy --workspace --all-targets --locked --target x86_64-unknown-linux-musl -- -D warnings";
    assert_eq!(linux::args(clippy).join(" "), own);
    let is_next = matches!(&steps[2], Step::Linux(args) if args.join(" ") == own);
    assert_eq!(is_next, cfg!(target_os = "macos"));
}

#[test]
fn one_line_names_each_missing_tool_of_the_clippy_for_linux() {
    assert_eq!(linux::skipped(|_| true), None);
    let line = linux::skipped(|name| name == "zig").expect("a line");
    assert!(
        line.contains("SKIPPED") && line.ends_with(": x86_64-unknown-linux-musl, cargo-zigbuild"),
        "{line}"
    );
    assert_eq!(line.lines().count(), 1);
}
