//! The replacement of `HEAD` copies the author, the committer and the
//! key of the signature of the old commit (11e; D120, D160), with the
//! real git in a temporary repository with no setting of the developer.

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ikarita_exec::{Call, Finished, find_program};

use crate::tests::{Folder, env};
use crate::{Git, ReplaceError, Replaced};

/// A run of a program in the folder, with the environment of the tests
/// (16b) and more variables.
pub(super) fn run(
    folder: &Path,
    home: &Path,
    program: &str,
    args: &[&str],
    more: &[(&str, OsString)],
) -> Finished {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let program = find_program(program, Some(&path)).expect("the program on the PATH");
    let call = env(home).into_iter().fold(
        Call::new(program, folder, Duration::from_secs(60)).env_clear(),
        |call, (key, value)| call.env(key, value),
    );
    more.iter()
        .fold(call, |call, (key, value)| call.env(key, value))
        .args(args)
        .run()
        .expect("the program runs")
}

/// A test repository: the folder of the test, and `repo/` in it.
pub(super) struct Repo {
    pub(super) folder: Folder,
    pub(super) path: PathBuf,
}

impl Repo {
    /// A repository on `main` with one commit.
    pub(super) fn new() -> Repo {
        let folder = Folder::new();
        let path = folder.0.join("repo");
        fs::create_dir_all(&path).expect("a folder");
        let repo = Repo { folder, path };
        repo.git(&["init", "-q"]);
        repo.git(&["checkout", "-q", "-b", "main"]);
        repo.write("a.txt", "a\n");
        repo.git(&["add", "-A"]);
        repo.git(&["commit", "-q", "--no-gpg-sign", "-m", "first"]);
        repo
    }

    pub(super) fn write(&self, name: &str, text: &str) {
        fs::write(self.path.join(name), text).expect("a file");
    }

    /// Git with more variables; its output as bytes.
    pub(super) fn git_with(&self, more: &[(&str, OsString)], args: &[&str]) -> Vec<u8> {
        let finished = run(&self.path, &self.path, "git", args, more);
        assert!(
            finished.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&finished.stderr)
        );
        finished.stdout
    }

    pub(super) fn git(&self, args: &[&str]) -> String {
        String::from_utf8_lossy(&self.git_with(&[], args)).into_owned()
    }

    pub(super) fn head(&self) -> String {
        self.git(&["rev-parse", "HEAD"]).trim().to_owned()
    }

    pub(super) fn object(&self, revision: &str) -> Vec<u8> {
        self.git_with(&[], &["cat-file", "commit", revision])
    }

    /// The git of the tool, with the temporary folder of the system in
    /// the folder of the test.
    pub(super) fn tool(&self) -> Git {
        let tmp = self.folder.0.join("tmp");
        fs::create_dir_all(&tmp).expect("a folder");
        let mut env = env(&self.folder.0);
        env.push(("TMPDIR".into(), tmp.into_os_string()));
        Git::find(&env, &self.folder.0).expect("git on the PATH")
    }

    /// Adds a new file to the index and replaces `HEAD` with its tree.
    pub(super) fn replace(&self) -> Result<Option<Replaced>, ReplaceError> {
        self.write("map.md", &format!("map of {}\n", self.head()));
        self.git(&["add", "map.md"]);
        let git = self.tool();
        let tree = git.write_tree(&self.path, None).expect("a tree");
        git.replace_head(&self.path, &tree, "test: replace")
    }

    /// A branch `side` with the commit `add b`, and `main` with `add c`.
    pub(super) fn two_branches(&self) {
        self.git(&["checkout", "-q", "-b", "side"]);
        self.write("b.txt", "b\n");
        self.git(&["add", "b.txt"]);
        self.git(&["commit", "-q", "-m", "add b"]);
        self.git(&["checkout", "-q", "main"]);
        self.write("c.txt", "c\n");
        self.git(&["add", "c.txt"]);
        self.git(&["commit", "-q", "-m", "add c"]);
    }
}

/// The commit object with no `tree` header and no `gpgsig…` header (with
/// the lines that go on with a space after it).
pub(super) fn but_tree_and_signature(object: &[u8]) -> Vec<u8> {
    let at = object
        .windows(2)
        .position(|pair| pair == b"\n\n")
        .expect("a message");
    let mut kept = Vec::new();
    let mut dropping = false;
    for line in object[..at].split(|byte| *byte == b'\n') {
        if line.starts_with(b" ") {
            if !dropping {
                kept.extend_from_slice(line);
                kept.push(b'\n');
            }
            continue;
        }
        dropping = line.starts_with(b"tree ") || line.starts_with(b"gpgsig");
        if !dropping {
            kept.extend_from_slice(line);
            kept.push(b'\n');
        }
    }
    kept.extend_from_slice(&object[at..]);
    kept
}

/// The value of the `gpgsig` header, its lines joined.
pub(super) fn signature(object: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(object);
    let mut lines = text.lines();
    let first = lines.find_map(|line| line.strip_prefix("gpgsig "))?;
    let mut all = vec![first.to_owned()];
    all.extend(
        lines
            .map_while(|line| line.strip_prefix(' '))
            .map(str::to_owned),
    );
    Some(all.join("\n"))
}

#[test]
fn copies_the_author_and_the_committer_of_the_commit_object() {
    let repo = Repo::new();
    repo.git_with(
        &[
            ("GIT_AUTHOR_NAME", "Ren\u{e9} Author".into()),
            ("GIT_AUTHOR_DATE", "1500000000 +0200".into()),
            ("GIT_COMMITTER_NAME", "Old Committer".into()),
            ("GIT_COMMITTER_EMAIL", "old@example.com".into()),
            ("GIT_COMMITTER_DATE", "1500000100 -0130".into()),
        ],
        &[
            "commit",
            "-q",
            "--no-gpg-sign",
            "--allow-empty",
            "-m",
            "second",
        ],
    );
    let before = repo.object("HEAD");
    // The tool runs with another committer and no date in its
    // environment: the new commit still has the old committer and date.
    let replaced = repo.replace().expect("a run").expect("a replacement");
    let after = repo.object("HEAD");
    assert_eq!(repo.head(), replaced.new);
    assert_ne!(after, before);
    assert_eq!(
        but_tree_and_signature(&after),
        but_tree_and_signature(&before)
    );
    let has = |line: &[u8]| after.windows(line.len()).any(|window| window == line);
    assert!(has(
        "\nauthor Ren\u{e9} Author <author@example.com> 1500000000 +0200\n".as_bytes()
    ));
    assert!(has(
        b"\ncommitter Old Committer <old@example.com> 1500000100 -0130\n"
    ));
}

#[test]
fn the_reflog_names_the_replaced_commit_and_the_commit_that_undoes_it() {
    let repo = Repo::new();
    repo.two_branches();
    repo.git(&[
        "merge",
        "-q",
        "--no-ff",
        "--no-gpg-sign",
        "-m",
        "merge side",
        "side",
    ]);
    let old = repo.head();
    let parent = repo.git(&["rev-parse", "HEAD^1"]).trim().to_owned();
    repo.replace().expect("a run").expect("a replacement");
    assert_eq!(
        repo.git(&["reflog", "-1", "--format=%gs"]),
        format!(
            "test: replace {}; to undo the commit, reset to {}\n",
            &old[..12],
            &parent[..12]
        )
    );
    assert_eq!(repo.git(&["rev-parse", "HEAD@{1}"]).trim(), old);
    assert_eq!(repo.git(&["rev-parse", "HEAD@{2}"]).trim(), parent);
}

#[test]
fn a_root_commit_has_no_commit_to_reset_to_in_the_reflog() {
    let repo = Repo::new();
    let old = repo.head();
    repo.replace().expect("a run").expect("a replacement");
    assert_eq!(
        repo.git(&["reflog", "-1", "--format=%gs"]),
        format!("test: replace {}\n", &old[..12])
    );
}

/// Writes a commit object with the author line of the function as `HEAD`,
/// and gives the commit.
fn with_author(repo: &Repo, author: impl Fn(&[u8]) -> Vec<u8>) -> String {
    let raw = repo.object("HEAD");
    let mut object = Vec::new();
    for line in raw.split_inclusive(|byte| *byte == b'\n') {
        match line.strip_prefix(b"author ") {
            Some(rest) => object.extend(author(rest)),
            None => object.extend_from_slice(line),
        }
    }
    let file = repo.folder.0.join("object");
    fs::write(&file, object).expect("a file");
    let path = file.to_string_lossy().into_owned();
    let commit = repo.git(&["hash-object", "--literally", "-t", "commit", "-w", &path]);
    repo.git(&["update-ref", "HEAD", commit.trim()]);
    commit.trim().to_owned()
}

#[test]
fn an_author_that_git_cannot_write_again_stops_the_replacement() {
    // An author line with no date, and a name that is not UTF-8: git
    // writes the first with no date and the second as UTF-8, so the
    // author would change. The commit stays as it is.
    let no_date = |rest: &[u8]| {
        let end = rest
            .iter()
            .position(|byte| *byte == b'>')
            .expect("an e-mail");
        [b"author ", &rest[..=end], b"\n"].concat()
    };
    let latin = |rest: &[u8]| {
        let start = rest
            .iter()
            .position(|byte| *byte == b'<')
            .expect("an e-mail");
        [b"author Ren\xe9 ", &rest[start..]].concat()
    };
    for author in [&no_date as &dyn Fn(&[u8]) -> Vec<u8>, &latin] {
        let repo = Repo::new();
        let commit = with_author(&repo, author);
        assert_eq!(
            repo.replace(),
            Err(ReplaceError::Refused {
                old: commit.clone(),
                reason: "its author or committer cannot be copied exactly".to_owned(),
            })
        );
        assert_eq!(repo.head(), commit);
    }
}

/// Writes an executable script.
pub(super) fn script(path: &Path, body: &str) {
    fs::write(path, format!("#!/bin/sh\n{body}\n")).expect("a script");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("a mode");
}
