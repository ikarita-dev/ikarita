//! `share` and `unshare` without a share service (14c, 10e "Each
//! message"): the checks of the options, `share --list`, and `unshare`
//! where the record decides. No test here makes a request: each one stops
//! before the network, and the variable of the service names a port of
//! `localhost` where nothing listens.

use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use super::harness::{Ran, TestRepo};
use super::messages::assert_error;

const ID: &str = "3q2-7wAAAAC-ASNFZ4mrzQ";
const TOKEN: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";

/// Runs the tool with `CI=true` and a local address in the variable of
/// the service, so that no run can reach a real service.
fn run(repo: &TestRepo, args: &[&str]) -> Ran {
    let ci = OsString::from("true");
    let guard = OsString::from("http://127.0.0.1:9");
    repo.run_with(args, &[("CI", &ci), ("IKARITA_SHARE_SERVICE", &guard)])
}

fn record_file(repo: &TestRepo) -> PathBuf {
    let home = repo.folder().join("home");
    let data = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else {
        home.join(".local/share")
    };
    data.join("ikarita/shares.json")
}

fn write_record(repo: &TestRepo, text: &str) {
    let file = record_file(repo);
    fs::create_dir_all(file.parent().expect("a folder")).expect("a folder");
    fs::write(file, text).expect("the record");
}

fn entry(id: &str, service: &str, created: &str, expires: &str, commit: &str) -> String {
    format!(
        r#"{{"id":"{id}","service":"{service}","deleteToken":"{TOKEN}","created":"{created}","expires":"{expires}","repository":"shop","commit":{commit}}}"#
    )
}

fn shares(entries: &[String]) -> String {
    format!(r#"{{"format":1,"shares":[{}]}}"#, entries.join(","))
}

fn error_of(repo: &TestRepo, args: &[&str], code: &str, message: &str) {
    let text = run(repo, args);
    let mut with_json = args.to_vec();
    with_json.push("--json");
    let json = run(repo, &with_json);
    assert_error(&text, &json, code, message);
}

#[test]
fn the_options_of_share_are_checked_before_the_repository() {
    let repo = TestRepo::new();
    for value in ["0", "91", "x", "07", "1.5"] {
        error_of(
            &repo,
            &["share", &format!("--days={value}")],
            "bad-days",
            &format!("--days must be a whole number from 1 to 90, not '{value}'."),
        );
    }
    for address in [
        "http://example.com",
        "https://example.com/path",
        "https://user@example.com",
    ] {
        error_of(
            &repo,
            &["share", "--service", address],
            "bad-service",
            &format!(
                "the address of the share service is not valid: {address}. Use https://<host>, or http://localhost:<port> for a local test."
            ),
        );
    }
    // The variable is checked as the option is.
    let bad = OsString::from("ftp://example.com");
    let ran = repo.run_with(&["share"], &[("IKARITA_SHARE_SERVICE", &bad)]);
    assert_eq!(ran.code, Some(2));
    assert!(
        ran.stderr.starts_with(
            "ikarita: the address of the share service is not valid: ftp://example.com."
        )
    );
    error_of(
        &repo,
        &["share", "view=nothing"],
        "bad-position",
        "the position 'view=nothing' is not valid: 'nothing' is not a view (structure, change, impact).",
    );
}

#[test]
fn share_list_reads_only_the_record() {
    let repo = TestRepo::new();
    let outside = repo.folder().join("tmp");
    // No record: no share, and no repository is needed.
    let ran = repo
        .command(&["share", "--list"])
        .env("CI", "true")
        .current_dir(&outside)
        .output()
        .expect("the binary runs");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "This computer has no share that has not stopped yet.\n"
    );
    let other = "3q2-7wAAAAC-ASNFZ4mrzA";
    let stopped = "3q2-7wAAAAC-ASNFZ4mrzB";
    write_record(
        &repo,
        &shares(&[
            entry(
                ID,
                "https://share.example",
                "2026-12-01T10:00:00Z",
                "2099-01-01T00:00:00Z",
                "\"3f2a9c1e5b7d0000000000000000000000000000\"",
            ),
            entry(
                other,
                "http://localhost:8787",
                "2026-12-05T10:00:00Z",
                "2099-02-01T00:00:00Z",
                "null",
            ),
            entry(
                stopped,
                "https://share.example",
                "2026-11-01T10:00:00Z",
                "2026-11-02T10:00:00Z",
                "null",
            ),
        ]),
    );
    let before = fs::read(record_file(&repo)).expect("the record");
    let ran = run(&repo, &["share", "--list"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(
        ran.stdout,
        format!(
            "{other}  shop  -  made 2026-12-05  stops 2099-02-01  http://localhost:8787\n{ID}  shop  3f2a9c1  made 2026-12-01  stops 2099-01-01  https://share.example\n"
        )
    );
    let ran = run(&repo, &["share", "--list", "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    let items = document["shares"]["items"].as_array().expect("the items");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["commit"], Value::Null);
    assert_eq!(
        items[1]["commit"],
        "3f2a9c1e5b7d0000000000000000000000000000"
    );
    assert!(!ran.stdout.contains(TOKEN));
    assert_eq!(document["shares"]["warnings"], Value::Array(Vec::new()));
    // The list writes nothing.
    assert_eq!(fs::read(record_file(&repo)).expect("the record"), before);
    // A damaged record.
    write_record(&repo, "{\"format\":1,\"shares\":[{}]}");
    let path = record_file(&repo);
    error_of(
        &repo,
        &["share", "--list"],
        "shares-damaged",
        &format!(
            "the record of shares {} is damaged. Move it away, then run the command again.",
            path.display()
        ),
    );
}

#[test]
fn unshare_without_the_network() {
    let repo = TestRepo::new();
    for argument in [
        "nothing",
        "https://share.example/x/3q2-7wAAAAC-ASNFZ4mrzQ",
        "http://example.com/s/3q2-7wAAAAC-ASNFZ4mrzQ",
    ] {
        error_of(
            &repo,
            &["unshare", argument],
            "bad-share-argument",
            &format!("'{argument}' is not a shared link or an identifier."),
        );
    }
    let unknown = format!(
        "this computer did not make the share {ID}, so it has no delete key for it. Only the computer that made a share can delete it. It stops by itself on its date."
    );
    // No record.
    error_of(&repo, &["unshare", ID], "share-unknown", &unknown);
    // A record of the same identifier on another service.
    write_record(
        &repo,
        &shares(&[entry(
            ID,
            "https://share.example",
            "2026-11-01T10:00:00Z",
            "2026-11-02T10:00:00Z",
            "null",
        )]),
    );
    let link = format!("https://other.example/s/{ID}#k={TOKEN}");
    error_of(&repo, &["unshare", &link], "share-unknown", &unknown);
    // A share that already stopped: no request, the record forgets it.
    let outside = repo.folder().join("tmp");
    let ran = repo
        .command(&["unshare", &format!("https://SHARE.example:443/s/{ID}#k=x")])
        .env("CI", "true")
        .current_dir(&outside)
        .output()
        .expect("the binary runs");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        format!("The share {ID} already stopped on 2026-11-02. Nothing to delete.\n")
    );
    let record: Value =
        serde_json::from_str(&fs::read_to_string(record_file(&repo)).expect("the record"))
            .expect("JSON");
    assert_eq!(record["shares"], Value::Array(Vec::new()));
    write_record(
        &repo,
        &shares(&[entry(
            ID,
            "https://share.example",
            "2026-11-01T10:00:00Z",
            "2026-11-02T10:00:00Z",
            "null",
        )]),
    );
    let ran = run(&repo, &["unshare", ID, "--json"]);
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    assert_eq!(document["unshare"]["result"], "already-stopped");
    assert_eq!(document["unshare"]["service"], "https://share.example");
    // A usage error.
    let ran = run(&repo, &["unshare"]);
    assert_eq!(ran.code, Some(2));
    assert_eq!(
        ran.stderr,
        "ikarita: \"ikarita unshare\" needs a link or an identifier. For example: ikarita unshare 3q2-7wAAAAC-ASNFZ4mrzQ.\n"
    );
}
