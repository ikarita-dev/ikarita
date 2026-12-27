//! A command that only reads keeps the index of the person as it is (13a),
//! also when a file has a new time and the same content.

use std::fs::{self, File};
use std::os::unix::fs::MetadataExt;
use std::time::{Duration, SystemTime};

use super::harness::TestRepo;

/// The index as a file: git writes a new one and renames it.
fn index(repo: &TestRepo) -> (u64, Vec<u8>) {
    let file = repo.root.join(".git/index");
    let number = fs::metadata(&file).expect("an index").ino();
    (number, fs::read(&file).expect("an index"))
}

#[test]
fn no_command_that_reads_writes_the_index() {
    let repo = TestRepo::with_example("rust-request-library");
    assert_eq!(repo.run(&["map"]).code, Some(0));
    repo.commit_all();
    let text = repo.read("src/clock.rs").replace("\"today\"", "\"now\"");
    repo.write("src/clock.rs", &text);
    let file = File::options()
        .append(true)
        .open(repo.root.join("src/notify.rs"))
        .expect("a file");
    let past = SystemTime::now() - Duration::from_secs(100);
    file.set_modified(past).expect("a time");
    let page = repo.folder().join("page.html");
    let page = page.to_str().expect("a path");
    let before = index(&repo);
    for args in [
        &["check", "--base", "HEAD"][..],
        &["map", "--dry-run"],
        &["map", "--json", "--dry-run"],
        &["comment", "--since", "HEAD"],
        &["describe", "--stale"],
        &["open", "--out", page],
        &["open", "--out", page, "--since", "HEAD"],
        &["map"],
    ] {
        let ran = repo.run(args);
        assert!(matches!(ran.code, Some(0 | 1)), "{args:?}: {}", ran.stderr);
        assert!(index(&repo) == before, "{args:?} wrote the index");
    }
}
