//! Hostile file names in each call of the git history: each call reads
//! exactly the file meant, never another file, never a name as an option
//! and never a name as pathspec magic, also when the environment asks for
//! global pathspec magic.

use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::path::Path;

use super::super::tests::{Folder, env, setup};
use super::super::{Git, Lines};
use super::{commit, empty, head};

/// The hostile names: a colon, a comma, a space, a line break, a leading
/// `-`, the glob characters and a leading `:`, and a name that ends in
/// `:1,2` as the end of a range.
const HOSTILE: [&str; 11] = [
    "a:b.rs",
    "a,b.rs",
    "a b.rs",
    "a\nb.rs",
    "-x.rs",
    "--all",
    "*.rs",
    "?.rs",
    "[a].rs",
    ":c.rs",
    ":(top)d.rs",
];

/// The names that a hostile name would match as magic or as an option.
const DECOYS: [&str; 7] = ["x.rs", "a.rs", "b.rs", "c.rs", "d.rs", "ab.rs", "1,2"];

/// A repository: one commit with all files of three lines, then one
/// commit for each hostile name that changes its line 2, then one commit
/// that changes each decoy. Gives the repository, the first commit and the
/// commit of each hostile name.
fn history(folder: &Folder) -> (std::path::PathBuf, String, Vec<String>) {
    let repo = empty(folder);
    for name in HOSTILE.iter().chain(&DECOYS) {
        fs::write(repo.join(name), "1\n2\n3\n").expect("a file");
    }
    let first = commit(&repo, "x.rs", "1\n2\n3\n", 1_000);
    let mut commits = Vec::new();
    for (number, name) in HOSTILE.iter().enumerate() {
        let time = 2_000 + u32::try_from(number).expect("a number");
        commits.push(commit(&repo, name, "1\nchanged\n3\n", time));
    }
    for name in DECOYS {
        fs::write(repo.join(name), "1\ndecoy\n3\n").expect("a file");
    }
    commit(&repo, "x.rs", "1\ndecoy\n3\n", 9_000);
    (repo, first, commits)
}

/// Git with the global pathspec magic of the person turned on: the calls
/// must turn it off.
fn magic_git(folder: &Path) -> Git {
    let mut env = env(folder);
    env.push(("GIT_GLOB_PATHSPECS".into(), "1".into()));
    env.push(("GIT_ICASE_PATHSPECS".into(), "1".into()));
    Git::find(&env, folder).expect("git on the PATH")
}

#[test]
fn each_history_call_reads_only_the_hostile_file() {
    let folder = Folder::new();
    let (repo, first, commits) = history(&folder);
    for git in [super::git(&folder.0), magic_git(&folder.0)] {
        for (name, changed) in HOSTILE.iter().zip(&commits) {
            let line = Lines {
                path: name,
                first: 2,
                last: 2,
            };
            let last = git.last_change(&repo, &[line]).expect("a change");
            assert_eq!(
                last.map(|(commit, _)| commit).as_ref(),
                Some(changed),
                "{name:?}"
            );
            assert_eq!(
                git.count_commits(&repo, changed, &[name]),
                Ok(0),
                "{name:?}"
            );
            assert_eq!(git.count_commits(&repo, &first, &[name]), Ok(1), "{name:?}");
            let whole = Lines {
                path: name,
                first: 1,
                last: 3,
            };
            assert_eq!(git.span_changes(&repo, &first, whole), Ok(1), "{name:?}");
            assert_eq!(git.span_changes(&repo, changed, whole), Ok(0), "{name:?}");
        }
    }
}

#[test]
fn the_diff_and_the_status_read_only_the_hostile_file() {
    let folder = Folder::new();
    let (repo, _, _) = history(&folder);
    for name in DECOYS {
        fs::write(repo.join(name), "decoy changed\n").expect("a file");
    }
    for git in [super::git(&folder.0), magic_git(&folder.0)] {
        for name in HOSTILE {
            let diff = git.diff_head(&repo, &[name], false).expect("a diff");
            assert!(
                diff.is_empty(),
                "{name:?}: {}",
                String::from_utf8_lossy(&diff)
            );
        }
    }
    let mut decoys: Vec<Vec<u8>> = DECOYS.iter().map(|name| name.as_bytes().to_vec()).collect();
    for name in HOSTILE {
        fs::write(repo.join(name), "1\nnow\n3\n").expect("a file");
        let diff = super::git(&folder.0)
            .diff_head(&repo, &[name], false)
            .expect("a diff");
        let text = String::from_utf8_lossy(&diff);
        assert_eq!(text.matches("diff --git").count(), 1, "{name:?}: {text}");
        assert!(text.contains("@@ -2 +2 @@"), "{name:?}: {text}");
        decoys.push(name.as_bytes().to_vec());
    }
    decoys.sort();
    for git in [super::git(&folder.0), magic_git(&folder.0)] {
        let mut paths: Vec<Vec<u8>> = git
            .status_entries(&repo, "docs/ikarita")
            .expect("a status")
            .into_iter()
            .map(|entry| entry.path)
            .collect();
        paths.sort();
        assert_eq!(paths, decoys);
    }
}

#[test]
fn the_status_exclude_stays_with_a_hostile_name_beside_it() {
    let folder = Folder::new();
    let repo = empty(&folder);
    commit(&repo, "docs/ikarita/README.md", "map\n", 1_000);
    let git = magic_git(&folder.0);
    fs::write(repo.join("docs/ikarita/README.md"), "changed\n").expect("a file");
    fs::write(repo.join("docs/ikarita/*"), "x\n").expect("a file");
    fs::write(repo.join("docs/:!ikarita"), "x\n").expect("a file");
    fs::write(repo.join("docs/ikarita*"), "x\n").expect("a file");
    let mut paths: Vec<Vec<u8>> = git
        .status_entries(&repo, "docs/ikarita")
        .expect("a status")
        .into_iter()
        .map(|entry| entry.path)
        .collect();
    paths.sort();
    assert_eq!(
        paths,
        [b"docs/:!ikarita".to_vec(), b"docs/ikarita*".to_vec()]
    );
    assert_eq!(head(&repo).len(), 40);
}

#[test]
fn the_status_gives_a_name_that_is_not_utf8_as_its_bytes() {
    let folder = Folder::new();
    let repo = empty(&folder);
    commit(&repo, "a.rs", "a\n", 1_000);
    let name = OsString::from_vec(b"caf\xe9.rs".to_vec());
    // Some file systems (APFS) refuse a name that is not UTF-8.
    if fs::write(repo.join(&name), "x\n").is_err() {
        return;
    }
    fs::write(repo.join("caf.rs"), "x\n").expect("a file");
    setup(&repo, &["add", "-A"]);
    let mut paths: Vec<Vec<u8>> = super::git(&folder.0)
        .status_entries(&repo, "docs/ikarita")
        .expect("a status")
        .into_iter()
        .map(|entry| entry.path)
        .collect();
    paths.sort();
    assert_eq!(paths, [b"caf.rs".to_vec(), b"caf\xe9.rs".to_vec()]);
}
