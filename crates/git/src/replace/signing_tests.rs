//! The signature of a replaced commit (11e, "The signature"; D120): the
//! same key, `log.showSignature` changes nothing, and a commit with a key
//! or a kind of signature that the tool cannot sign again stays as it is.
//! OpenPGP uses a fake gpg that gives a fixed signature for each key; SSH
//! uses keys that `ssh-keygen` makes in the folder of the test, and skips
//! with no `ssh-keygen` or with git before 2.34.

use std::fs;
use std::path::PathBuf;

use super::tests::{Repo, but_tree_and_signature, run, script, signature};
use crate::{GitVersion, ReplaceError};

const FINGERPRINT_A: [u8; 20] = [0xA1; 20];
const FINGERPRINT_B: [u8; 20] = [0xB2; 20];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02X}")).collect()
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::new();
    for chunk in bytes.chunks(3) {
        let all = chunk
            .iter()
            .fold(0u32, |total, byte| (total << 8) | u32::from(*byte))
            << (8 * (3 - chunk.len()));
        for index in 0..4 {
            if index <= chunk.len() {
                text.push(char::from(
                    ALPHABET[((all >> (18 - 6 * index)) & 63) as usize],
                ));
            } else {
                text.push('=');
            }
        }
    }
    text
}

/// An armored OpenPGP signature packet of version 4 whose hashed area
/// names the fingerprint and whose other area names the key ID.
fn pgp_signature(fingerprint: &[u8; 20]) -> String {
    let mut body = vec![4, 0, 22, 8, 0, 29, 22, 33, 4];
    body.extend_from_slice(fingerprint);
    body.extend_from_slice(&[5, 2, 0, 0, 0, 1, 0, 10, 9, 16]);
    body.extend_from_slice(&fingerprint[12..]);
    body.extend_from_slice(&[0xAB, 0xCD, 0, 8, 0x55]);
    let mut packet = vec![0xC2, u8::try_from(body.len()).expect("a short packet")];
    packet.extend(body);
    format!(
        "-----BEGIN PGP SIGNATURE-----\n\n{}\n=AAAA\n-----END PGP SIGNATURE-----\n",
        base64(&packet)
    )
}

/// A fake gpg that writes the file `<key>.asc` of its folder for the key
/// of `-bsau <key>` (with no `!`), and the status lines of a signature.
/// The default key `test-key` signs as the key A.
fn fake_gpg(repo: &Repo) {
    let folder = repo.folder.0.join("gpg");
    fs::create_dir_all(&folder).expect("a folder");
    for (name, fingerprint) in [
        ("test-key".to_owned(), FINGERPRINT_A),
        (hex(&FINGERPRINT_A), FINGERPRINT_A),
        (hex(&FINGERPRINT_B), FINGERPRINT_B),
    ] {
        fs::write(
            folder.join(format!("{name}.asc")),
            pgp_signature(&fingerprint),
        )
        .expect("a file");
    }
    fs::write(
        folder.join("bad.asc"),
        "-----BEGIN PGP SIGNATURE-----\n\nfake\n-----END PGP SIGNATURE-----\n",
    )
    .expect("a file");
    fs::write(
        folder.join("x509.asc"),
        "-----BEGIN SIGNED MESSAGE-----\nMIIB\n-----END SIGNED MESSAGE-----\n",
    )
    .expect("a file");
    let program = folder.join("fake-gpg");
    script(
        &program,
        &format!(
            "for key; do :; done\nkey=${{key%!}}\ncat > /dev/null\necho '[GNUPG:] BEGIN_SIGNING H8' >&2\necho '[GNUPG:] SIG_CREATED D 22 8 00 1 0' >&2\ncat '{}/'\"$key\".asc",
            folder.display()
        ),
    );
    repo.git(&["config", "gpg.program", &program.to_string_lossy()]);
    repo.git(&["config", "user.signingkey", "test-key"]);
}

#[test]
fn an_openpgp_commit_is_signed_again_with_its_own_key() {
    let repo = Repo::new();
    fake_gpg(&repo);
    let key = format!("-S{}", hex(&FINGERPRINT_B));
    repo.git(&["commit", "-q", "--allow-empty", &key, "-m", "signed by B"]);
    let before = repo.object("HEAD");
    assert_eq!(
        signature(&before),
        Some(pgp_signature(&FINGERPRINT_B).trim_end().to_owned())
    );
    repo.replace().expect("a run").expect("a replacement");
    let after = repo.object("HEAD");
    assert_eq!(signature(&after), signature(&before));
    assert_eq!(
        but_tree_and_signature(&after),
        but_tree_and_signature(&before)
    );
}

#[test]
fn a_commit_with_no_signature_stays_unsigned_with_commit_gpgsign() {
    let repo = Repo::new();
    fake_gpg(&repo);
    repo.git(&["config", "commit.gpgSign", "true"]);
    repo.git(&[
        "commit",
        "-q",
        "--allow-empty",
        "--no-gpg-sign",
        "-m",
        "plain",
    ]);
    repo.replace().expect("a run").expect("a replacement");
    assert_eq!(signature(&repo.object("HEAD")), None);
}

#[test]
fn a_signature_that_the_tool_cannot_read_stops_the_replacement() {
    for (key, reason) in [
        ("-Sbad", "its signature cannot be read"),
        ("-Sx509", "it has a signature that is not OpenPGP or SSH"),
    ] {
        let repo = Repo::new();
        fake_gpg(&repo);
        repo.git(&["commit", "-q", "--allow-empty", key, "-m", "signed"]);
        let old = repo.head();
        assert_eq!(
            repo.replace(),
            Err(ReplaceError::Refused {
                old: old.clone(),
                reason: reason.to_owned()
            }),
            "{key}"
        );
        assert_eq!(repo.head(), old);
    }
}

/// SSH signing with the default key `k1`, a second key `k2`, both in the
/// allowed signers, `commit.gpgSign` and `log.showSignature`; `None`
/// (the test skips) with no `ssh-keygen`, with an `ssh-keygen` that
/// cannot sign, or with git before 2.34.
fn ssh_signing(repo: &Repo) -> Option<[PathBuf; 2]> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    if ikarita_exec::find_program("ssh-keygen", Some(&path)).is_none() {
        eprintln!("skipped: no ssh-keygen");
        return None;
    }
    let version = repo.tool().version(&repo.folder.0).expect("a version");
    let ssh = GitVersion {
        major: 2,
        minor: 34,
        patch: 0,
    };
    if version.is_none_or(|version| version < ssh) {
        eprintln!("skipped: git before 2.34 cannot sign with SSH");
        return None;
    }
    let folder = &repo.folder.0;
    let keys = ["k1", "k2"].map(|name| folder.join(name));
    let mut allowed = String::new();
    for key in &keys {
        let file = key.to_string_lossy();
        let args = ["-q", "-t", "ed25519", "-N", "", "-C", "test", "-f", &file];
        if !run(folder, folder, "ssh-keygen", &args, &[]).success() {
            eprintln!("skipped: ssh-keygen cannot make a key");
            return None;
        }
        let public = fs::read_to_string(format!("{file}.pub")).expect("a public key");
        allowed.push_str(&format!("author@example.com {public}"));
    }
    let probe = folder.join("probe");
    fs::write(&probe, "probe\n").expect("a file");
    let (key, probe) = (keys[0].to_string_lossy(), probe.to_string_lossy());
    let args = ["-Y", "sign", "-n", "git", "-f", &key, &probe];
    if !run(folder, folder, "ssh-keygen", &args, &[]).success() {
        eprintln!("skipped: ssh-keygen cannot sign");
        return None;
    }
    let signers = folder.join("allowed");
    fs::write(&signers, allowed).expect("a file");
    for (name, value) in [
        ("gpg.format", "ssh"),
        ("user.signingkey", &key),
        ("gpg.ssh.allowedSignersFile", &signers.to_string_lossy()),
        ("commit.gpgSign", "true"),
        ("log.showSignature", "true"),
    ] {
        repo.git(&["config", name, value]);
    }
    Some(keys)
}

/// The key of the signature of a revision, as git checks it.
fn key_of(repo: &Repo, revision: &str) -> String {
    let key = repo.git(&[
        "log",
        "-1",
        "--no-show-signature",
        "--format=%G?%GK",
        revision,
    ]);
    assert!(key.starts_with('G'), "{revision}: {key}");
    key
}

#[test]
fn with_log_show_signature_a_signed_merge_keeps_its_author_and_key() {
    let repo = Repo::new();
    let Some(_) = ssh_signing(&repo) else { return };
    repo.two_branches();
    repo.git(&["merge", "-q", "--no-ff", "-S", "-m", "signed merge", "side"]);
    let before = repo.object("HEAD");
    repo.replace().expect("a run").expect("a replacement");
    let after = repo.object("HEAD");
    assert_eq!(
        but_tree_and_signature(&after),
        but_tree_and_signature(&before)
    );
    let text = String::from_utf8_lossy(&after);
    assert!(
        text.contains("\nauthor Test Author <author@example.com> "),
        "{text}"
    );
    assert_eq!(key_of(&repo, "HEAD"), key_of(&repo, "HEAD@{1}"));
}

#[test]
fn with_log_show_signature_a_signed_cherry_pick_is_found_and_replaced() {
    let repo = Repo::new();
    let Some(_) = ssh_signing(&repo) else { return };
    repo.two_branches();
    repo.git(&["cherry-pick", "side"]);
    let git = repo.tool();
    assert_eq!(
        git.reflog_subject(&repo.path).expect("a subject"),
        "cherry-pick: add b"
    );
    let before = repo.object("HEAD");
    repo.replace().expect("a run").expect("a replacement");
    assert_eq!(
        but_tree_and_signature(&repo.object("HEAD")),
        but_tree_and_signature(&before)
    );
    assert_eq!(key_of(&repo, "HEAD"), key_of(&repo, "HEAD@{1}"));
}

#[test]
fn a_commit_signed_with_another_ssh_key_is_not_replaced() {
    let repo = Repo::new();
    let Some([_, other]) = ssh_signing(&repo) else {
        return;
    };
    repo.two_branches();
    let key = format!("-S{}", other.display());
    repo.git(&["merge", "-q", "--no-ff", &key, "-m", "merge side", "side"]);
    let old = repo.head();
    assert_eq!(
        repo.replace(),
        Err(ReplaceError::Refused {
            old: old.clone(),
            reason: "it is signed with a key that is not the default key".to_owned()
        })
    );
    assert_eq!(repo.head(), old);
}
