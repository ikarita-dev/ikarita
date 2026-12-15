//! The setting of the person never changes what the calls of the history
//! read: signatures shown by `git log`, decorations, colours, renames in
//! `status` and `diff`, hunks joined by context, relative paths, prefixes
//! and quoted paths.

use std::fs;
use std::path::Path;
use std::time::Duration;

use ikarita_exec::{Call, find_program};

use super::super::tests::{Folder, SSH_SIGNING, env, setup};
use super::super::{Lines, StatusEntry};
use super::{commit, empty, git, head};

/// The setting of a person that changes the output of git.
const SETTING: [(&str, &str); 13] = [
    ("log.showSignature", "true"),
    ("log.decorate", "full"),
    ("log.follow", "true"),
    ("log.abbrevCommit", "true"),
    ("color.ui", "always"),
    ("diff.noprefix", "true"),
    ("diff.mnemonicPrefix", "true"),
    ("diff.renames", "copies"),
    ("diff.interHunkContext", "10"),
    ("diff.relative", "true"),
    ("status.renames", "false"),
    ("status.relativePaths", "true"),
    ("core.quotePath", "true"),
];

/// A program of the test with the isolated environment; gives true when
/// it exits with 0.
fn run(program: &str, folder: &Path, args: &[&str]) -> bool {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let Some(program) = find_program(program, Some(&path)) else {
        return false;
    };
    let call = env(folder)
        .into_iter()
        .fold(
            Call::new(program, folder, Duration::from_secs(60)).env_clear(),
            |call, (key, value)| call.env(key, value),
        )
        .args(args);
    call.run().is_ok_and(|finished| finished.success())
}

/// Turns on the signing of each commit with an SSH key of the test, and
/// the check of the signatures, so that `git log` prints a signature
/// line. False, with no setting written, when this git cannot sign with
/// SSH (before 2.34: it rejects `gpg.format ssh`, and then each call of
/// git fails) or when `ssh-keygen` is missing or cannot sign.
fn sign_commits(folder: &Folder, repo: &Path) -> bool {
    let version = git(&folder.0).version(repo).expect("a version");
    if version.is_none_or(|version| version < SSH_SIGNING) {
        return false;
    }
    let key = folder.0.join("key");
    let key_text = key.to_string_lossy().into_owned();
    if !run(
        "ssh-keygen",
        &folder.0,
        &["-q", "-t", "ed25519", "-N", "", "-f", &key_text],
    ) {
        return false;
    }
    let probe = folder.0.join("probe");
    fs::write(&probe, "probe\n").expect("a file");
    let probe = probe.to_string_lossy();
    let sign = ["-Y", "sign", "-n", "git", "-f", &key_text, &probe];
    if !run("ssh-keygen", &folder.0, &sign) {
        return false;
    }
    let public = fs::read_to_string(folder.0.join("key.pub")).expect("a public key");
    let signers = folder.0.join("signers");
    fs::write(&signers, format!("author@example.com {public}")).expect("a file");
    let public_path = format!("{key_text}.pub");
    for (key, value) in [
        ("gpg.format", "ssh"),
        ("user.signingKey", public_path.as_str()),
        ("gpg.ssh.allowedSignersFile", &signers.to_string_lossy()),
        ("commit.gpgSign", "true"),
    ] {
        setup(repo, &["config", key, value]);
    }
    fs::write(repo.join("probe.txt"), "probe\n").expect("a file");
    setup(repo, &["add", "-A"]);
    setup(repo, &["commit", "-q", "-m", "probe"]);
    true
}

#[test]
fn the_setting_of_the_person_changes_no_result() {
    let folder = Folder::new();
    let repo = empty(&folder);
    let signed = sign_commits(&folder, &repo);
    let added = commit(&repo, "src/a.rs", "1\n2\n3\n4\n5\n6\n7\n8\n9\n", 1_000);
    let changed = commit(
        &repo,
        "src/a.rs",
        "1\nchanged\n3\n4\n5\n6\n7\n8\n9\n",
        2_000,
    );
    commit(&repo, "src/b.rs", "b\n", 3_000);
    commit(&repo, "old.rs", "o\n", 4_000);
    for (key, value) in SETTING {
        setup(&repo, &["config", key, value]);
    }
    if signed {
        let shown = super::super::tests::setup_output(&repo, &["log", "-1", "--format=%H"]);
        assert!(shown.lines().count() > 1, "git shows no signature: {shown}");
    }
    let git = git(&folder.0);
    assert_eq!(git.author_time(&repo, &changed), Ok(2_000));
    let line = Lines {
        path: "src/a.rs",
        first: 2,
        last: 2,
    };
    assert_eq!(
        git.last_change(&repo, &[line]),
        Ok(Some((changed.clone(), 2_000)))
    );
    let whole = Lines {
        path: "src/a.rs",
        first: 1,
        last: 9,
    };
    assert_eq!(git.span_changes(&repo, &added, whole), Ok(1));
    assert_eq!(git.count_commits(&repo, &added, &["src/a.rs"]), Ok(1));
    assert_eq!(head(&repo).len(), 40);
    // Two changes three lines apart stay two hunks.
    fs::write(repo.join("src/a.rs"), "x\n2\n3\n4\n5\n6\n7\n8\ny\n").expect("a file");
    let diff = git.diff_head(&repo, &["src/a.rs"], false).expect("a diff");
    let text = String::from_utf8_lossy(&diff);
    let headers: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("@@ -"))
        .collect();
    assert_eq!(headers.len(), 2, "{text}");
    assert!(headers[0].starts_with("@@ -1,2 +1,2 @@"), "{text}");
    // A rename stays a rename in `status`, and in `diff -M`.
    setup(&repo, &["mv", "old.rs", "dé.rs"]);
    let entries = git
        .status_entries(&repo.join("src"), "docs/map")
        .expect("a status");
    assert!(
        entries.contains(&StatusEntry {
            index: b'R',
            worktree: b' ',
            path: "dé.rs".as_bytes().to_vec(),
            old: Some(b"old.rs".to_vec()),
        }),
        "{entries:?}"
    );
    let diff = git
        .diff_head(&repo, &["old.rs", "dé.rs"], true)
        .expect("a diff");
    assert!(String::from_utf8_lossy(&diff).contains("rename from old.rs"));
}
