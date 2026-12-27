//! A file under a clean filter whose time is the one of the index is no
//! change, and no filter runs to know it (`filtered`).

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::freshness_tests::{git, repository};
use super::tests::{Folder, setup, setup_output};
use super::{Git, Side};

/// A repository with a file whose content in git is not the one on the
/// disk, and an index with the time of its files, as after a clone.
fn filtered(folder: &Folder) -> PathBuf {
    let repo = repository(folder);
    setup(&repo, &["config", "filter.demo.clean", "tr a-z A-Z"]);
    setup(&repo, &["config", "filter.demo.required", "true"]);
    fs::write(repo.join(".gitattributes"), "*.data filter=demo\n").expect("a file");
    fs::write(repo.join("one.data"), "one\n").expect("a file");
    fs::write(repo.join("two.data"), "two\n").expect("a file");
    same_time(&repo);
    setup(&repo, &["commit", "-q", "-m", "second"]);
    same_time(&repo);
    assert_eq!(setup_output(&repo, &["show", "HEAD:one.data"]), "ONE\n");
    repo
}

/// Adds each file, and gives the files and the index one time.
fn same_time(repo: &Path) {
    let past = SystemTime::now() - Duration::from_secs(100);
    let set = |file: PathBuf| {
        let file = File::options().append(true).open(file).expect("a file");
        file.set_modified(past).expect("a time");
    };
    for file in ["one.data", "two.data"] {
        set(repo.join(file));
    }
    setup(repo, &["add", "-A"]);
    set(repo.join(".git/index"));
}

fn letters(git: &Git, repo: &Path, base: &str) -> String {
    let files = git.changed_files(repo, base).expect("files");
    let words = files
        .iter()
        .map(|(letter, path)| format!("{letter} {path}"));
    words.collect::<Vec<_>>().join(", ")
}

#[test]
fn a_filtered_file_with_the_time_of_the_index_is_no_change() {
    let folder = Folder::new();
    let repo = filtered(&folder);
    let git = git(&folder.0);
    let paths = git.changed_paths(&repo, Some("HEAD"), Side::Working);
    assert_eq!(paths.expect("paths"), Vec::<String>::new());
    assert_eq!(letters(&git, &repo, "HEAD"), "");
    assert!(git.changed_entries(&repo).expect("entries").is_empty());
    assert!(git.same_as_head(&repo, "one.data").expect("an answer"));
    let renames = git.renames(&repo, Side::Working, &[]).expect("files");
    assert_eq!(renames.changed, Vec::<String>::new());
    let blobs = git.working_blobs(&repo, &["one.data"]).expect("blobs");
    let head = git.blob_hash(&repo, "HEAD", "one.data").expect("a blob");
    assert_eq!(blobs.blobs.get("one.data"), head.as_ref());
}

#[test]
fn a_changed_filtered_file_is_named() {
    let folder = Folder::new();
    let repo = filtered(&folder);
    let git = git(&folder.0);
    fs::write(repo.join("two.data"), "three\n").expect("a file");
    assert_eq!(letters(&git, &repo, "HEAD"), "M two.data");
    let entries = git.changed_entries(&repo).expect("entries");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].path, b"two.data");
    assert!(!git.same_as_head(&repo, "two.data").expect("an answer"));
}

/// The index can have another content than the base: the letter and the
/// hunks are the ones between the base and the index.
#[test]
fn a_change_since_an_older_commit_has_its_real_hunks() {
    let folder = Folder::new();
    let repo = filtered(&folder);
    let text = "one\nlast\n";
    fs::write(repo.join("one.data"), text).expect("a file");
    same_time(&repo);
    let git = git(&folder.0);
    let paths = git.changed_paths(&repo, Some("HEAD"), Side::Working);
    assert_eq!(paths.expect("paths"), ["one.data"]);
    for bytes in [
        git.file_hunks(&repo, "HEAD", Side::Working, "one.data"),
        git.diff_head(&repo, &["one.data"], false),
    ] {
        let hunks = String::from_utf8(bytes.expect("hunks")).expect("a text");
        assert!(hunks.ends_with("@@ -1,0 +2 @@ ONE\n+LAST\n"), "{hunks}");
    }
    let entries = git.changed_entries(&repo).expect("entries");
    assert_eq!((entries[0].index, entries[0].worktree), (b'M', b' '));
}
