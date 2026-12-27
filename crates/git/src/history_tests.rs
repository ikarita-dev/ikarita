//! The calls of the git history of the change view (13a, 13b), in
//! temporary repositories with the isolated setting of 16b. The hostile
//! file names are in `hostile`; the setting of the person that changes
//! the output of git is in `config`.

mod config;
mod hostile;
mod reasons;

use std::fs;
use std::path::{Path, PathBuf};

use super::tests::{Folder, env, setup, setup_output};
use super::{Git, Lines, StatusEntry};

pub(super) fn git(folder: &Path) -> Git {
    Git::find(&env(folder), folder).expect("git on the PATH")
}

/// A new repository in `repo/` of the folder, with no commit.
pub(super) fn empty(folder: &Folder) -> PathBuf {
    let repo = folder.0.join("repo");
    fs::create_dir_all(&repo).expect("a folder");
    setup(&repo, &["init", "-q"]);
    repo
}

/// Writes the file and commits all, with the author time; gives the
/// commit.
pub(super) fn commit(repo: &Path, path: &str, text: &str, time: u32) -> String {
    let file = repo.join(path);
    fs::create_dir_all(file.parent().expect("a parent")).expect("a folder");
    fs::write(file, text).expect("a file");
    setup(repo, &["add", "-A"]);
    let date = format!("--date=@{time} +0000");
    setup(repo, &["commit", "-q", "-m", "change", &date]);
    head(repo)
}

pub(super) fn head(repo: &Path) -> String {
    setup_output(repo, &["rev-parse", "HEAD"]).trim().to_owned()
}

fn entry(index: u8, worktree: u8, path: &str, old: Option<&str>) -> StatusEntry {
    StatusEntry {
        index,
        worktree,
        path: path.as_bytes().to_vec(),
        old: old.map(|old| old.as_bytes().to_vec()),
    }
}

#[test]
fn the_changed_files_have_the_letter_of_git_and_no_untracked_file() {
    let folder = Folder::new();
    let repo = empty(&folder);
    commit(&repo, "kept.rs", "k\n", 1_000);
    commit(&repo, "gone.rs", "g\n", 1_000);
    let base = commit(&repo, "a b/é.rs", "a\n", 1_000);
    commit(&repo, "new.rs", "n\n", 2_000);
    fs::remove_file(repo.join("gone.rs")).expect("no file");
    fs::write(repo.join("a b/é.rs"), "b\n").expect("a file");
    fs::write(repo.join("untracked.rs"), "u\n").expect("a file");
    let git = git(&folder.0);
    let mut files = git.changed_files(&repo, &base).expect("the files");
    files.sort();
    let list = [('A', "new.rs"), ('D', "gone.rs"), ('M', "a b/é.rs")];
    assert_eq!(files, list.map(|(letter, path)| (letter, path.to_owned())));
    assert!(git.changed_files(&repo, &"0".repeat(40)).is_err());
}

#[test]
fn the_status_has_each_change_but_the_map_folder() {
    let folder = Folder::new();
    let repo = empty(&folder);
    commit(&repo, "src/a.rs", "a\n", 1_000);
    commit(&repo, "docs/map/README.md", "map\n", 1_000);
    commit(&repo, "old.rs", "o\n", 1_000);
    let git = git(&folder.0);
    assert_eq!(git.status_entries(&repo, "docs/map"), Ok(Vec::new()));
    fs::write(repo.join("src/a.rs"), "b\n").expect("a file");
    fs::write(repo.join("docs/map/README.md"), "new map\n").expect("a file");
    fs::write(repo.join("docs/map/new.md"), "x\n").expect("a file");
    fs::write(repo.join("docs/mapX.rs"), "x\n").expect("a file");
    fs::write(repo.join("new.rs"), "n\n").expect("a file");
    setup(&repo, &["mv", "old.rs", "moved.rs"]);
    let mut entries = git.status_entries(&repo, "docs/map").expect("a status");
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    assert_eq!(
        entries,
        [
            entry(b'?', b'?', "docs/mapX.rs", None),
            entry(b'R', b' ', "moved.rs", Some("old.rs")),
            entry(b'?', b'?', "new.rs", None),
            entry(b' ', b'M', "src/a.rs", None),
        ]
    );
    // From a sub-folder, the paths are still from the root.
    let entries = git
        .status_entries(&repo.join("src"), "docs/map")
        .expect("a status");
    assert!(entries.iter().any(|entry| entry.path == b"src/a.rs"));
}

#[test]
fn an_ancestor_a_commit_of_another_branch_and_a_missing_commit() {
    let folder = Folder::new();
    let repo = empty(&folder);
    let first = commit(&repo, "a.rs", "1\n", 1_000);
    let second = commit(&repo, "a.rs", "2\n", 2_000);
    setup(&repo, &["checkout", "-q", "-b", "other", &first]);
    let other = commit(&repo, "b.rs", "b\n", 3_000);
    setup(&repo, &["checkout", "-q", "--orphan", "alone"]);
    let alone = commit(&repo, "c.rs", "c\n", 4_000);
    let git = git(&folder.0);
    let missing = "0123456789abcdef0123456789abcdef01234567";
    let tree = setup_output(&repo, &["rev-parse", &format!("{second}^{{tree}}")]);
    let all = [&first, &second, &other, missing, tree.trim()];
    let found = git
        .ancestors_among(&repo, &all, &second)
        .expect("the ancestors");
    let mut found: Vec<String> = found.into_iter().collect();
    found.sort();
    let mut wanted = vec![first.clone(), second.clone()];
    wanted.sort();
    assert_eq!(found, wanted);
    // No common ancestor (exit 1 of `merge-base`): the whole walk.
    let found = git
        .ancestors_among(&repo, &[&alone, &first], &second)
        .expect("the ancestors");
    assert!(found.len() == 1 && found.contains(&first), "{found:?}");
    // An ancestor that the walk reaches only through another commit of
    // the list, and a list with nothing that exists.
    let found = git
        .ancestors_among(&repo, &[&first, &other], &other)
        .expect("the ancestors");
    assert_eq!(found.len(), 2);
    assert!(
        git.ancestors_among(&repo, &[missing], &second)
            .expect("none")
            .is_empty()
    );
    assert!(
        git.ancestors_among(&repo, &[], &second)
            .expect("none")
            .is_empty()
    );
}

#[test]
fn a_shallow_clone_and_the_author_time() {
    let folder = Folder::new();
    let repo = empty(&folder);
    commit(&repo, "a.rs", "1\n", 1_000);
    let second = commit(&repo, "a.rs", "2\n", 1_700_000_000);
    let git = git(&folder.0);
    assert_eq!(git.is_shallow(&repo), Ok(false));
    assert_eq!(git.author_time(&repo, &second), Ok(1_700_000_000));
    let url = format!("file://{}", repo.display());
    setup(&folder.0, &["clone", "-q", "--depth", "1", &url, "shallow"]);
    assert_eq!(git.is_shallow(&folder.0.join("shallow")), Ok(true));
}

/// git gives no hunks of a file over 20 MB, so it does not take the memory of
/// all its lines.
#[test]
fn a_very_large_file_has_no_hunks() {
    let folder = Folder::new();
    let repo = empty(&folder);
    let line = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcde\n";
    let base = commit(&repo, "a.rs", &line.repeat(340_000), 1_000);
    fs::write(repo.join("a.rs"), "small\n").expect("a file");
    let git = git(&folder.0);
    let head = git.diff_head(&repo, &["a.rs"], false).expect("a diff");
    let side = super::Side::Working;
    let since = git.file_hunks(&repo, &base, side, "a.rs").expect("a diff");
    for diff in [head, since] {
        let text = String::from_utf8_lossy(&diff);
        assert!(text.contains("\nBinary files "), "{} bytes", text.len());
        assert!(text.len() < 1000, "{} bytes", text.len());
    }
}

#[test]
fn the_hunks_of_a_file_against_head() {
    let folder = Folder::new();
    let repo = empty(&folder);
    commit(&repo, "a.rs", "1\n2\n3\n4\n", 1_000);
    commit(&repo, "b.rs", "b\n", 1_000);
    fs::write(repo.join("a.rs"), "1\nnew\n3\n4\n").expect("a file");
    fs::write(repo.join("b.rs"), "c\n").expect("a file");
    let git = git(&folder.0);
    let diff = git.diff_head(&repo, &["a.rs"], false).expect("a diff");
    let text = String::from_utf8_lossy(&diff);
    assert!(text.contains("@@ -2 +2 @@"), "{text}");
    assert!(!text.contains("b.rs"), "{text}");
    // A rename shows as a rename with -M.
    setup(&repo, &["mv", "a.rs", "c.rs"]);
    let diff = git
        .diff_head(&repo, &["a.rs", "c.rs"], true)
        .expect("a diff");
    let text = String::from_utf8_lossy(&diff);
    assert!(text.contains("rename from a.rs"), "{text}");
}

#[test]
fn the_last_change_of_lines_and_the_counts_after_it() {
    let folder = Folder::new();
    let repo = empty(&folder);
    let added = commit(&repo, "src/a.rs", "/// doc\nfn a() {}\nfn b() {}\n", 1_000);
    let doc = commit(
        &repo,
        "src/a.rs",
        "/// new doc\nfn a() {}\nfn b() {}\n",
        2_000,
    );
    commit(
        &repo,
        "src/a.rs",
        "/// new doc\nfn a() {}\nfn c() {}\n",
        3_000,
    );
    commit(&repo, "src/other.rs", "x\n", 4_000);
    let git = git(&folder.0);
    let doc_line = Lines {
        path: "src/a.rs",
        first: 1,
        last: 1,
    };
    assert_eq!(
        git.last_change(&repo, &[doc_line]),
        Ok(Some((doc.clone(), 2_000)))
    );
    // With two ranges, the newest commit that changed any of them.
    let body = Lines {
        path: "src/a.rs",
        first: 3,
        last: 3,
    };
    let newest = git.last_change(&repo, &[doc_line, body]).expect("a change");
    assert_eq!(newest.map(|(_, time)| time), Some(3_000));
    assert_eq!(git.last_change(&repo, &[]), Ok(None));
    let whole = Lines {
        path: "src/a.rs",
        first: 1,
        last: 3,
    };
    assert_eq!(git.span_changes(&repo, &doc, whole), Ok(1));
    assert_eq!(git.span_changes(&repo, &added, whole), Ok(2));
    assert_eq!(git.count_commits(&repo, &doc, &["src/a.rs"]), Ok(1));
    let both = ["src/a.rs", "src/other.rs"];
    assert_eq!(git.count_commits(&repo, &doc, &both), Ok(2));
    assert_eq!(git.count_commits(&repo, &doc, &["gone.rs"]), Ok(0));
    assert_eq!(git.count_commits(&repo, &doc, &[]), Ok(0));
}

#[test]
fn the_last_change_follows_a_rename() {
    let folder = Folder::new();
    let repo = empty(&folder);
    commit(&repo, "a.rs", "/// doc\nfn a() {}\n", 1_000);
    let doc = commit(&repo, "a.rs", "/// changed\nfn a() {}\n", 2_000);
    setup(&repo, &["mv", "a.rs", "b.rs"]);
    setup(
        &repo,
        &["commit", "-q", "-m", "rename", "--date=@3000 +0000"],
    );
    let git = git(&folder.0);
    let lines = Lines {
        path: "b.rs",
        first: 1,
        last: 1,
    };
    assert_eq!(git.last_change(&repo, &[lines]), Ok(Some((doc, 2_000))));
}

#[test]
fn a_range_outside_the_file_fails() {
    let folder = Folder::new();
    let repo = empty(&folder);
    commit(&repo, "a.rs", "1\n", 1_000);
    let git = git(&folder.0);
    let lines = Lines {
        path: "missing.rs",
        first: 1,
        last: 1,
    };
    assert!(git.last_change(&repo, &[lines]).is_err());
}
