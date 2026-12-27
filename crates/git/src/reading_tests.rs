//! Each call that only reads keeps the index of the person, and gives the
//! same answer (`reading`).

use std::fs::{self, File};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::{Duration, SystemTime};

use super::freshness_tests::{git, repository};
use super::tests::{Folder, setup};
use super::{Git, Side};

fn set_time(file: &Path, time: SystemTime) {
    let file = File::options().append(true).open(file).expect("a file");
    file.set_modified(time).expect("a time");
}

/// The index as a file: git writes a new one and renames it.
fn index(repo: &Path) -> (u64, SystemTime, Vec<u8>) {
    let file = repo.join(".git/index");
    let data = fs::metadata(&file).expect("an index");
    let time = data.modified().expect("a time");
    (data.ino(), time, fs::read(&file).expect("an index"))
}

/// The answers of each call that reads the working folder.
fn answers(git: &Git, repo: &Path) -> Vec<String> {
    let hunks = git.file_hunks(repo, "HEAD", Side::Working, "a.txt");
    let head = git.diff_head(repo, &["a.txt", "src/b.rs"], false);
    let lines = |bytes: Vec<u8>| {
        let text = String::from_utf8(bytes).expect("a text");
        let has = |line: &&str| line.starts_with(['+', '-']);
        text.lines().filter(has).collect::<Vec<_>>().join(" ")
    };
    vec![
        format!("{:?}", git.changed_paths(repo, Some("HEAD"), Side::Working)),
        format!("{:?}", git.changed_files(repo, "HEAD")),
        lines(hunks.expect("hunks")),
        lines(head.expect("hunks")),
        format!("{:?}", git.same_as_head(repo, "src/b.rs")),
        format!("{}", git.changed_entries(repo).expect("entries").len()),
        format!("{}", git.status_entries(repo, "x").expect("entries").len()),
    ]
}

const CHANGED: [&str; 7] = [
    "Ok([\"a.txt\"])",
    "Ok([('M', \"a.txt\")])",
    "--- a/a.txt +++ b/a.txt -a +b",
    "--- a/a.txt +++ b/a.txt -a +b",
    "Ok(true)",
    "1",
    "1",
];

/// A file with a new time and the same content is no change, and no call
/// writes it into the index.
#[test]
fn a_file_with_only_a_new_time_does_not_make_git_write_the_index() {
    let folder = Folder::new();
    let repo = repository(&folder);
    fs::write(repo.join("a.txt"), "b\n").expect("a file");
    let past = SystemTime::now() - Duration::from_secs(100);
    for file in ["src/b.rs", "run.sh"] {
        set_time(&repo.join(file), past);
    }
    let before = index(&repo);
    assert_eq!(answers(&git(&folder.0), &repo), CHANGED);
    assert!(index(&repo) == before, "a call wrote the index");
    // The copies are gone.
    let left = fs::read_dir(folder.0.join("tmp")).expect("a folder");
    assert_eq!(left.count(), 0);
}

/// A change that keeps the size and the time of the file: git finds it only
/// because the index is not newer than the file. So the copy has the time of
/// the index.
#[test]
fn a_change_in_the_second_of_the_index_is_found() {
    let folder = Folder::new();
    let repo = repository(&folder);
    setup(&repo, &["config", "core.trustctime", "false"]);
    let past = SystemTime::now() - Duration::from_secs(100);
    let file = repo.join("a.txt");
    set_time(&file, past);
    setup(&repo, &["add", "a.txt"]);
    set_time(&repo.join(".git/index"), past);
    fs::write(&file, "b\n").expect("a file");
    set_time(&file, past);
    let before = index(&repo);
    assert_eq!(answers(&git(&folder.0), &repo), CHANGED);
    assert!(index(&repo) == before, "a call wrote the index");
}

/// A repository where no file was added has no index.
#[test]
fn a_repository_with_no_index_has_an_answer() {
    let folder = Folder::new();
    let repo = repository(&folder);
    fs::rename(repo.join(".git/index"), folder.0.join("old")).expect("a move");
    let git = git(&folder.0);
    let files = git.changed_files(&repo, "HEAD").expect("files");
    assert!(files.iter().all(|(letter, _)| *letter == 'D'), "{files:?}");
    assert_eq!(files.len(), 4);
    assert!(!repo.join(".git/index").exists());
}
