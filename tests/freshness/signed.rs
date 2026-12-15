//! A signed merge and a signed cherry-pick that the hook replaces, with
//! `log.showSignature=true` and SSH signing (11e; audit of M2, findings 1
//! and 11): the author, the committer and the key stay, and the reflog
//! names the undo. The keys are made with `ssh-keygen` in the test folder;
//! the tests skip with no `ssh-keygen`, or with git before 2.34, which
//! cannot sign with SSH.

use std::fs;
use std::process::{Command, Stdio};

use super::support::{Fresh, line_with};

/// `ssh-keygen` in the test folder; true when it ran and succeeded.
fn ssh_keygen(fresh: &Fresh, args: &[&str]) -> bool {
    Command::new("ssh-keygen")
        .current_dir(fresh.repo.folder())
        .args(args)
        .stdin(Stdio::null())
        .output()
        .is_ok_and(|output| output.status.success())
}

/// The repository with its map and hooks, a branch `side` with the
/// commit `alpha`, `main` with the commit `beta`, and SSH signing of each
/// commit with a key of the test folder, the allowed signers and
/// `log.showSignature`. `None` when the test must skip.
fn signed_branches() -> Option<Fresh> {
    let fresh = Fresh::new();
    let version = fresh.git(&["--version"]);
    let numbers: Vec<u64> = version
        .trim_start_matches("git version ")
        .split(['.', ' '])
        .take(2)
        .map(|part| part.trim().parse().unwrap_or(0))
        .collect();
    if numbers < vec![2, 34] {
        eprintln!("skipped: {} cannot sign with SSH", version.trim());
        return None;
    }
    let key = fresh.repo.folder().join("signing-key");
    let file = key.to_string_lossy().into_owned();
    if !ssh_keygen(
        &fresh,
        &["-q", "-t", "ed25519", "-N", "", "-C", "test", "-f", &file],
    ) {
        eprintln!("skipped: no ssh-keygen that makes a key");
        return None;
    }
    let probe = fresh.repo.folder().join("probe");
    fs::write(&probe, "probe\n").expect("a file");
    if !ssh_keygen(
        &fresh,
        &[
            "-Y",
            "sign",
            "-n",
            "git",
            "-f",
            &file,
            &probe.to_string_lossy(),
        ],
    ) {
        eprintln!("skipped: ssh-keygen cannot sign");
        return None;
    }
    let public = fs::read_to_string(format!("{file}.pub")).expect("a public key");
    let signers = fresh.repo.folder().join("allowed-signers");
    fs::write(&signers, format!("author@example.com {public}")).expect("a file");
    for (name, value) in [
        ("gpg.format", "ssh"),
        ("user.signingkey", file.as_str()),
        ("gpg.ssh.allowedSignersFile", &signers.to_string_lossy()),
        ("commit.gpgSign", "true"),
        ("log.showSignature", "true"),
    ] {
        fresh.git(&["config", name, value]);
    }
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.add_module("alpha");
    fresh.commit("alpha");
    fresh.git(&["checkout", "-q", "main"]);
    fresh.add_bin_module("beta");
    fresh.commit("beta");
    Some(fresh)
}

/// The commit object without its `tree` and `gpgsig` headers.
fn but_tree_and_signature(fresh: &Fresh, revision: &str) -> String {
    let object = fresh.git(&["cat-file", "commit", revision]);
    let (headers, message) = object.split_once("\n\n").expect("a message");
    let mut kept = Vec::new();
    let mut dropping = false;
    for line in headers.lines() {
        if !line.starts_with(' ') {
            dropping = line.starts_with("tree ") || line.starts_with("gpgsig");
        }
        if !dropping {
            kept.push(line);
        }
    }
    format!("{}\n\n{message}", kept.join("\n"))
}

/// The hook replaced `HEAD`: it differs from the commit that git made
/// only in its tree and its signature, both are good signatures of the
/// same key, the map is right, and the reflog names the undo.
fn replaced_with_the_same_identity(fresh: &Fresh, stderr: &str) {
    line_with(stderr, "ikarita: the map was added to the commit ");
    let (new, old, before) = (
        fresh.rev("HEAD"),
        fresh.rev("HEAD@{1}"),
        fresh.rev("HEAD@{2}"),
    );
    assert_ne!(new, old);
    assert_eq!(
        but_tree_and_signature(fresh, &new),
        but_tree_and_signature(fresh, &old)
    );
    let author = fresh.git(&[
        "log",
        "-1",
        "--no-show-signature",
        "--format=%an <%ae> %ad|%cn <%ce> %cd",
        &new,
    ]);
    assert!(
        author.starts_with("Test Author <author@example.com> "),
        "{author}"
    );
    let key = |revision: &str| {
        fresh.git(&[
            "log",
            "-1",
            "--no-show-signature",
            "--format=%G?%GK",
            revision,
        ])
    };
    assert!(key(&new).starts_with('G'), "{}", key(&new));
    assert_eq!(key(&new), key(&old));
    assert_eq!(
        fresh.git(&["reflog", "-1", "--no-show-signature", "--format=%gs"]),
        format!(
            "ikarita: add the map to the commit {}; to undo the commit, reset to {}\n",
            &old[..12],
            &before[..12]
        )
    );
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "");
}

#[test]
fn a_signed_merge_with_log_show_signature_keeps_its_author_and_key() {
    let Some(fresh) = signed_branches() else {
        return;
    };
    let ran = fresh.git_ran(&["merge", "--no-ff", "-S", "-m", "signed merge", "side"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    replaced_with_the_same_identity(&fresh, &ran.stderr);
}

#[test]
fn a_signed_cherry_pick_with_log_show_signature_is_replaced() {
    let Some(fresh) = signed_branches() else {
        return;
    };
    let ran = fresh.git_ran(&["cherry-pick", "side"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    replaced_with_the_same_identity(&fresh, &ran.stderr);
    assert_eq!(
        fresh.git(&["log", "-1", "--no-show-signature", "--format=%s"]),
        "alpha\n"
    );
}
