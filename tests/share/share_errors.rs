//! Each error of `share` (14c, "Tests", 3 and 7): a stopped service, one
//! that never answers, an unknown version, too many locked bytes, too many
//! requests, an address that answers HTML or a redirect, a position with
//! an unknown part, and a damaged record. Each exits 2 with nothing
//! shared; the errors that the tool finds itself send no request.

use std::fs;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::fake::{Fake, Reply, closed_port};
use super::service::{Service, VERSION};
use super::tool::{big_repo, record_file, run, tiny_repo};
use crate::harness::{Ran, TestRepo};

/// Checks an error: exit 2, nothing on standard output, and the line.
fn assert_error(ran: &Ran, message: &str) {
    assert_eq!(ran.code, Some(2), "{}", ran.stderr);
    assert_eq!(ran.stdout, "");
    assert_eq!(
        ran.stderr.lines().next(),
        Some(format!("ikarita: {message}").as_str())
    );
}

/// The code of the JSON error of a run with `--json`.
fn json_code(ran: &Ran) -> String {
    let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    document["error"]["code"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

fn share(repo: &TestRepo, service: &str, more: &[&str]) -> Ran {
    let mut args = vec!["share", "--service", service];
    args.extend_from_slice(more);
    run(repo, &args)
}

#[test]
fn a_stopped_service_is_share_network() {
    let repo = tiny_repo();
    let address = format!("http://127.0.0.1:{}", closed_port());
    let ran = share(&repo, &address, &[]);
    assert_eq!(ran.code, Some(2));
    let line = ran.stderr.lines().next().expect("a line");
    let start = format!("ikarita: cannot reach the share service at {address}: ");
    assert!(line.starts_with(&start), "{line}");
    assert!(line.ends_with(". Nothing was shared. Check the network, then run the command again."));
    assert!(!line.contains("os error"), "{line}");
    assert_eq!(
        json_code(&share(&repo, &address, &["--json"])),
        "share-network"
    );
    assert!(!record_file(&repo).exists());
}

#[test]
fn a_service_that_does_not_answer_is_share_timeout() {
    let silent = Fake::start(Reply::Silent(Duration::from_secs(70)));
    let repo = tiny_repo();
    let start = Instant::now();
    let ran = share(&repo, &silent.origin(), &[]);
    let took = start.elapsed();
    assert_error(
        &ran,
        &format!(
            "the share service at {} did not answer in 60 seconds. If it stored the map, nobody can open it, because the key is not kept; it stops by itself. Run the command again.",
            silent.origin()
        ),
    );
    assert!(
        took >= Duration::from_secs(59) && took < Duration::from_secs(69),
        "{took:?}"
    );
    assert_eq!(silent.requests().len(), 1);
}

#[test]
fn a_service_with_no_view_of_this_version_is_version_unknown() {
    let service = Service::without_view();
    let repo = tiny_repo();
    let ran = share(&repo, &service.origin(), &[]);
    assert_error(
        &ran,
        &format!(
            "the share service at {} has no view for ikarita {VERSION}. Install a released version of ikarita, or send to your own service with --service.",
            service.origin()
        ),
    );
}

#[test]
fn too_many_locked_bytes_are_refused_before_any_request() {
    let listener = Fake::start(Reply::Raw(Vec::new()));
    let repo = big_repo();
    let ran = share(&repo, &listener.origin(), &["--json"]);
    assert_eq!(ran.code, Some(2), "{}", ran.stderr);
    assert_eq!(json_code(&ran), "too-large");
    let line = ran.stderr.lines().next().expect("a line");
    assert!(line.starts_with("ikarita: the locked map is "), "{line}");
    assert!(line.ends_with(" bytes; the share service accepts at most 2097152 bytes (2 MiB). Share the page as a file: \"ikarita open --out <file>\"."), "{line}");
    assert!(listener.requests().is_empty());
}

#[test]
fn too_many_requests_from_one_address() {
    // The limit of the local runtime is approximate (14b, "Tests", 3): one
    // of 20 quick shares gets 429.
    let service = Service::start();
    let repo = tiny_repo();
    let mut refused = None;
    for _ in 0..20 {
        let ran = share(&repo, &service.origin(), &[]);
        if ran.code != Some(0) {
            refused = Some(ran);
            break;
        }
    }
    let ran = refused.expect("one share gets 429");
    assert_error(
        &ran,
        "the share service received too many shares from this address. Wait 60 seconds, then run the command again.",
    );
}

#[test]
fn an_address_that_answers_html_or_a_redirect_is_share_answer() {
    let repo = tiny_repo();
    for (status, answer) in [
        (
            200,
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 13\r\n\r\n<html></html>",
        ),
        (
            302,
            "HTTP/1.1 302 Found\r\nLocation: https://example.invalid/\r\nContent-Length: 0\r\n\r\n",
        ),
        (
            500,
            "HTTP/1.1 500 Oops\r\nContent-Type: text/html\r\nContent-Length: 4\r\n\r\noops",
        ),
    ] {
        let fake = Fake::start(Reply::Raw(answer.as_bytes().to_vec()));
        let ran = share(&repo, &fake.origin(), &[]);
        assert_error(
            &ran,
            &format!(
                "the answer of {} (HTTP {status}) is not an answer of an ikarita share service. Check the address.",
                fake.origin()
            ),
        );
        // No redirect is followed.
        assert_eq!(fake.requests().len(), 1);
    }
}

#[test]
fn a_position_with_an_unknown_part_sends_no_request() {
    // 14c, "Tests", 7.
    let listener = Fake::start(Reply::Raw(Vec::new()));
    let repo = tiny_repo();
    let ran = share(&repo, &listener.origin(), &["open=crate:nothing"]);
    assert_eq!(ran.code, Some(2), "{}", ran.stderr);
    let line = ran.stderr.lines().next().expect("a line");
    assert!(
        line.starts_with("ikarita: the position 'open=crate:nothing' is not valid: "),
        "{line}"
    );
    assert!(listener.requests().is_empty());
}

#[test]
fn a_damaged_record_stops_the_share_before_any_request() {
    let listener = Fake::start(Reply::Raw(Vec::new()));
    let repo = tiny_repo();
    let file = record_file(&repo);
    fs::create_dir_all(file.parent().expect("a folder")).expect("a folder");
    fs::write(&file, "not json").expect("a file");
    let ran = share(&repo, &listener.origin(), &[]);
    assert_error(
        &ran,
        &format!(
            "the record of shares {} is damaged. Move it away, then run the command again.",
            file.display()
        ),
    );
    let ran = share(&repo, &listener.origin(), &["--json"]);
    assert_eq!(json_code(&ran), "shares-damaged");
    assert!(listener.requests().is_empty());
    assert_eq!(fs::read_to_string(&file).expect("the file"), "not json");
}
