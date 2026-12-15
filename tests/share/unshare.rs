//! `unshare` for each row of its table against the local service (14c,
//! "Tests", 5), and two `share` at the same time (14c, "Tests", 4).

use std::time::Duration;

use serde_json::Value;

use super::api::new_sender;
use super::fake::{Fake, Reply, closed_port, seen};
use super::http::Request;
use super::service::{Service, new_state};
use super::tool::{link_parts, record, run, tiny_repo, write_record};
use crate::harness::{Ran, TestRepo};

const TOKEN: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";
const ID: &str = "3q2-7wAAAAC-ASNFZ4mrzQ";

fn shared(repo: &TestRepo, service: &str, more: &[&str]) -> Value {
    let mut args = vec!["share", "--service", service, "--json"];
    args.extend_from_slice(more);
    let ran = run(repo, &args);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    serde_json::from_str::<Value>(&ran.stdout).expect("JSON")["share"].clone()
}

fn ids(repo: &TestRepo) -> Vec<String> {
    record(repo)["shares"]
        .as_array()
        .expect("the shares")
        .iter()
        .map(|entry| entry["id"].as_str().expect("an id").to_owned())
        .collect()
}

/// Gives the share in the record another valid delete token; gives back
/// the real one.
fn change_token(repo: &TestRepo, id: &str, token: &str) -> String {
    let mut value = record(repo);
    let mut old = String::new();
    for entry in value["shares"].as_array_mut().expect("the shares") {
        if entry["id"] == id {
            old = entry["deleteToken"].as_str().expect("a token").to_owned();
            entry["deleteToken"] = Value::from(token);
        }
    }
    let text = serde_json::to_string_pretty(&value).expect("JSON");
    std::fs::write(super::tool::record_file(repo), format!("{text}\n")).expect("the record");
    old
}

fn assert_line(ran: &Ran, code: i32, line: &str) {
    assert_eq!(ran.code, Some(code), "{}", ran.stderr);
    if code == 0 {
        assert_eq!(ran.stdout, format!("{line}\n"));
    } else {
        assert_eq!(ran.stderr.lines().next(), Some(line));
    }
}

#[test]
fn two_shares_at_the_same_time_then_deleted_and_gone() {
    let service = Service::start();
    let origin = service.origin();
    let repo = tiny_repo();
    let links: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..2)
            .map(|_| {
                scope.spawn(|| {
                    shared(&repo, &origin, &[])["link"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned()
                })
            })
            .collect();
        runs.into_iter()
            .map(|run| run.join().expect("a share"))
            .collect()
    });
    assert_eq!(ids(&repo).len(), 2);
    // 204: deleted with the link; the record forgets it.
    let (url, _, _) = link_parts(&links[0]);
    let first = url.rsplit('/').next().expect("an id").to_owned();
    let ran = run(&repo, &["unshare", &links[0]]);
    assert_line(
        &ran,
        0,
        &format!("Deleted the share {first}. The link no longer opens the map."),
    );
    assert!(!ids(&repo).contains(&first));
    let page = Request::new("GET", &format!("/s/{first}"))
        .header("CF-Connecting-IP", &new_sender())
        .send(service.port);
    assert_eq!(page.status, 404);
    // 404: the share is no longer on the service.
    let (url, _, _) = link_parts(&links[1]);
    let second = url.rsplit('/').next().expect("an id").to_owned();
    let token = record(&repo)["shares"]
        .as_array()
        .expect("the shares")
        .iter()
        .find(|entry| entry["id"] == second.as_str())
        .and_then(|entry| entry["deleteToken"].as_str())
        .expect("a token")
        .to_owned();
    let gone = Request::new("DELETE", &format!("/api/v1/shares/{second}"))
        .header("CF-Connecting-IP", &new_sender())
        .header("Ikarita-Delete-Token", &token)
        .send(service.port);
    assert_eq!(gone.status, 204);
    let ran = run(&repo, &["unshare", &second, "--json"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let result: Value = serde_json::from_str(&ran.stdout).expect("JSON");
    assert_eq!(result["unshare"]["result"], "gone");
    assert_eq!(result["unshare"]["service"], origin.as_str());
    assert!(ids(&repo).is_empty());
    let ran = run(&repo, &["unshare", &second]);
    assert_eq!(ran.code, Some(2));
    assert!(ran.stderr.starts_with(&format!(
        "ikarita: this computer did not make the share {second}"
    )));
}

#[test]
fn a_wrong_delete_key_then_a_share_that_stopped() {
    let state = new_state();
    let service = Service::with(&state, 0, None);
    let repo = tiny_repo();
    let id = shared(&repo, &service.origin(), &["--days", "1"])["id"]
        .as_str()
        .expect("an id")
        .to_owned();
    // 403: the record is kept.
    let token = change_token(&repo, &id, TOKEN);
    let ran = run(&repo, &["unshare", &id]);
    assert_line(
        &ran,
        2,
        &format!("ikarita: the share service refused the delete key of {id}."),
    );
    assert_eq!(ids(&repo), std::slice::from_ref(&id));
    change_token(&repo, &id, &token);
    // 410: two days later on the service; the record still has it.
    let origin = service.origin();
    drop(service);
    let later = Service::with(&state, 2 * 86_400, None);
    let address = later.origin();
    let mut value = record(&repo);
    value["shares"][0]["service"] = Value::from(address.as_str());
    std::fs::write(
        super::tool::record_file(&repo),
        serde_json::to_string(&value).expect("JSON"),
    )
    .expect("the record");
    assert_ne!(origin, address);
    let ran = run(&repo, &["unshare", &id]);
    assert_line(
        &ran,
        0,
        &format!("The share {id} no longer exists on the service: it stopped or was deleted."),
    );
    assert!(ids(&repo).is_empty());
}

#[test]
fn no_answer_a_time_out_and_other_answers_keep_the_record() {
    let repo = tiny_repo();
    let closed = format!("http://127.0.0.1:{}", closed_port());
    let silent = Fake::start(Reply::Silent(Duration::from_secs(70)));
    let error = r#"{"error":{"code":"server-error","message":"The share service had an error."}}"#;
    let refused = Fake::start(Reply::Raw(
        format!(
            "HTTP/1.1 500 Internal\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{error}",
            error.len()
        )
        .into_bytes(),
    ));
    let html = Fake::start(Reply::Raw(
        b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 2\r\n\r\nhi".to_vec(),
    ));
    let cases = [
        (closed.clone(), format!("ikarita: cannot reach the share service at {closed}: ")),
        (refused.origin(), "ikarita: the share service refused the map: The share service had an error. (server-error).".to_owned()),
        (html.origin(), format!("ikarita: the answer of {} (HTTP 200) is not an answer of an ikarita share service. Check the address.", html.origin())),
        (silent.origin(), format!("ikarita: the share service at {} did not answer in 60 seconds.", silent.origin())),
    ];
    for (service, line) in cases {
        write_record(&repo, &[(ID, &service, TOKEN, "2099-01-01T00:00:00Z")]);
        let ran = run(&repo, &["unshare", ID]);
        assert_eq!(ran.code, Some(2), "{}", ran.stderr);
        assert!(ran.stderr.starts_with(&line), "{}", ran.stderr);
        assert_eq!(ids(&repo), [ID]);
    }
    // The request: the delete token, the User-Agent, no body.
    let request = seen(&refused.requests()[0]);
    assert_eq!(request.line, format!("DELETE /api/v1/shares/{ID} HTTP/1.1"));
    let mut names: Vec<String> = request
        .headers
        .iter()
        .map(|(name, value)| {
            if name.eq_ignore_ascii_case("ikarita-delete-token") {
                assert_eq!(value, TOKEN);
            }
            name.to_ascii_lowercase()
        })
        .collect();
    names.sort();
    assert_eq!(names, ["host", "ikarita-delete-token", "user-agent"]);
    assert!(request.body.is_empty());
}
