//! `share` against the local service (14c, "Tests", 1, 2, 4 and 6;
//! 14a, "Tests", 3): the link, its key and its position, the request that
//! the service receives, the snapshot inside the locked bytes, the output,
//! the record, and `share --list`.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use serde_json::Value;

use super::api::new_sender;
use super::fake::{Fake, Reply, seen};
use super::http::Request;
use super::service::{Service, VERSION};
use super::tool::{
    before_and_after, key_of, link_parts, record, record_file, run, snapshot_of_page, tiny_repo,
};
use crate::harness::TestRepo;

const POSITION: &str = "view=impact&open=crate:shop-api";

/// The snapshot without `made` and `mode`, the two values that differ
/// between `open --out` and `share` (14a, "Tests", 3).
fn without_made_and_mode(text: &str) -> Value {
    let mut value: Value = serde_json::from_str(text).expect("a snapshot");
    let object = value.as_object_mut().expect("an object");
    object.remove("made").expect("made");
    object.remove("mode").expect("mode");
    value
}

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|_| panic!("JSON, not {text}"))
}

#[test]
fn a_share_sends_the_locked_snapshot_of_open_and_prints_its_link() {
    let service = Service::start();
    let proxy = Fake::start(Reply::Forward(service.port));
    let address = proxy.origin();
    let repo = before_and_after("example-shop");
    // `open --out` and `share` at the same moment (14a, "Tests", 3).
    let page = repo.folder().join("tmp/page.html");
    let opened = run(
        &repo,
        &[
            "open",
            "--out",
            "../tmp/page.html",
            "--since",
            "HEAD~1",
            POSITION,
        ],
    );
    assert_eq!(opened.code, Some(0), "{}", opened.stderr);
    let ran = run(
        &repo,
        &[
            "share",
            POSITION,
            "--since",
            "HEAD~1",
            "--days",
            "7",
            "--service",
            &address,
            "--json",
        ],
    );
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(ran.stderr, "");
    let result = json(&ran.stdout)["share"].clone();
    let id = result["id"].as_str().expect("an id").to_owned();
    let link = result["link"].as_str().expect("a link").to_owned();
    let (url, key, position) = link_parts(&link);
    assert_eq!(url, format!("{address}/s/{id}"));
    assert_eq!(key.len(), 43);
    assert_eq!(position, POSITION);
    assert_eq!(result["service"], address.as_str());
    assert_eq!(result["repository"], "repo");
    assert_eq!(result["uncommitted"], false);
    assert_eq!(result["recorded"], true);
    assert_eq!(result["warnings"], Value::Array(Vec::new()));
    // The keys in the order of 14c: the lines with an indent of 4.
    let keys: Vec<&str> = ran
        .stdout
        .lines()
        .filter_map(|line| line.strip_prefix("    \""))
        .filter_map(|line| line.split('"').next())
        .collect();
    assert_eq!(
        keys,
        [
            "id",
            "link",
            "service",
            "bytes",
            "created",
            "expires",
            "repository",
            "commit",
            "uncommitted",
            "recorded",
            "warnings"
        ]
    );
    // 14c, "Tests", 2: exactly the headers of "The request", and the body
    // is the locked bytes.
    let requests = proxy.requests();
    assert_eq!(requests.len(), 1);
    let request = seen(&requests[0]);
    assert_eq!(request.line, "POST /api/v1/shares HTTP/1.1");
    let mut names: Vec<String> = request
        .headers
        .iter()
        .map(|(name, _)| name.to_ascii_lowercase())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "content-length",
            "content-type",
            "host",
            "ikarita-days",
            "ikarita-delete-hash",
            "ikarita-version",
            "user-agent"
        ]
    );
    let header = |name: &str| {
        request
            .headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.clone())
            .expect("the header")
    };
    assert_eq!(header("host"), format!("127.0.0.1:{}", proxy.port));
    assert_eq!(header("user-agent"), format!("ikarita/{VERSION}"));
    assert_eq!(header("content-type"), "application/octet-stream");
    assert_eq!(header("ikarita-version"), VERSION);
    assert_eq!(header("ikarita-days"), "7");
    assert_eq!(header("content-length"), request.body.len().to_string());
    assert_eq!(result["bytes"], request.body.len());
    // The service stored exactly those bytes.
    let stored = Request::new("GET", &format!("/api/v1/shares/{id}"))
        .header("CF-Connecting-IP", &new_sender())
        .send(service.port);
    assert_eq!(stored.status, 200);
    assert_eq!(stored.body, request.body);
    // The key of the link opens them, and the snapshot is the one of
    // `open --out`, except `made` and `mode`.
    let plain = ikarita_share::unlock(&request.body, &key_of(&key)).expect("the key opens it");
    let plain = String::from_utf8(plain).expect("UTF-8");
    let shared: Value = json(&plain);
    assert_eq!(shared["mode"], "shared");
    assert_eq!(shared["start"], POSITION);
    let page = fs::read_to_string(page).expect("the page");
    assert_eq!(
        without_made_and_mode(&plain),
        without_made_and_mode(&snapshot_of_page(&page))
    );
    // The record (14c, "Tests", 4): the modes 700 and 600, and the delete
    // token is never in the output; the hash of the token was sent.
    let file = record_file(&repo);
    let mode = |path: &std::path::Path| fs::metadata(path).expect("there").permissions().mode();
    assert_eq!(mode(file.parent().expect("a folder")) & 0o777, 0o700);
    assert_eq!(mode(&file) & 0o777, 0o600);
    let entry = record(&repo)["shares"][0].clone();
    assert_eq!(entry["id"], id.as_str());
    assert_eq!(entry["service"], address.as_str());
    assert_eq!(entry["created"], result["created"]);
    assert_eq!(entry["expires"], result["expires"]);
    let token = entry["deleteToken"].as_str().expect("a token");
    assert!(!ran.stdout.contains(token) && !ran.stderr.contains(token));
    assert_eq!(header("ikarita-delete-hash"), sha256_hex(token));
    // The link stops 7 days after it was made, by the time of the service.
    let created = result["created"].as_str().expect("created");
    let expires = result["expires"].as_str().expect("expires");
    assert_eq!(seconds(expires) - seconds(created), 7 * 86_400);
}

/// A share leaves the computer: the snapshot inside the locked bytes has
/// `a person` and never the name of the person who wrote a description; a
/// tool with its model stays (29a, D596).
#[test]
fn a_share_hides_the_name_of_a_person() {
    let service = Service::start();
    let proxy = Fake::start(Reply::Forward(service.port));
    let address = proxy.origin();
    let repo = tiny_repo();
    repo.write("src/lib.rs", "pub mod one;\n");
    repo.write("src/one.rs", "pub fn f() {}\n");
    for (part, by) in [
        ("src/lib.rs", "human:Zoé Quist-9"),
        ("src/one.rs", "tool/model-1"),
    ] {
        let ran = run(&repo, &["describe", part, "A text.", "--by", by]);
        assert_eq!(ran.code, Some(0), "{part}: {ran:?}");
    }
    let ran = run(&repo, &["share", "--service", &address, "--json"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let result = json(&ran.stdout)["share"].clone();
    let (_, key, _) = link_parts(result["link"].as_str().expect("a link"));
    let request = seen(&proxy.requests()[0]);
    let plain = ikarita_share::unlock(&request.body, &key_of(&key)).expect("the key opens it");
    let plain = String::from_utf8(plain).expect("UTF-8");
    assert!(!plain.contains("Quist") && !plain.contains("human"));
    assert!(plain.contains("\"by\":\"a person\""));
    assert!(plain.contains("\"by\":\"tool/model-1\""));
}

#[test]
fn the_text_output_and_the_list() {
    let service = Service::start();
    let address = service.origin();
    let repo = tiny_repo();
    // A change that is not committed.
    repo.write("src/lib.rs", "//! A tiny crate, changed.\npub fn f() {}\n");
    let ran = run(&repo, &["share", "--service", &format!("{address}/")]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let lines: Vec<&str> = ran.stdout.lines().collect();
    assert_eq!(lines.len(), 5, "{}", ran.stdout);
    let head = repo.git(&["rev-parse", "HEAD"]);
    assert_eq!(
        lines[0],
        format!(
            "Shared the map of repo at commit {}, with changes that are not committed.",
            &head[..7]
        )
    );
    let (url, _, position) = link_parts(lines[1]);
    assert_eq!(position, "");
    let id = url.rsplit('/').next().expect("an id").to_owned();
    assert_eq!(url, format!("{address}/s/{id}"));
    assert!(
        lines[2].starts_with("Sent ")
            && lines[2].ends_with(&format!(" bytes of locked data to {address}."))
    );
    let entry = record(&repo)["shares"][0].clone();
    let stops = &entry["expires"].as_str().expect("expires")[..10];
    assert_eq!(
        lines[3],
        format!("The link stops on {stops} (UTC). To delete it before: ikarita unshare {id}")
    );
    assert_eq!(
        lines[4],
        "Each person who has the complete link can open the map and read the names of the files."
    );
    assert_eq!(
        lines[5],
        "New code in no commit can be on the map as a box. No other file that is in no commit is named."
    );
    // `share --list`: no network, the record, the delete token never.
    let made = &entry["created"].as_str().expect("created")[..10];
    let listed = run(&repo, &["share", "--list"]);
    assert_eq!(listed.code, Some(0));
    assert_eq!(
        listed.stdout,
        format!(
            "{id}  repo  {}  made {made}  stops {stops}  {address}\n",
            &head[..7]
        )
    );
    let listed = run(&repo, &["share", "--list", "--json"]);
    let items = json(&listed.stdout)["shares"]["items"].clone();
    assert_eq!(items[0]["id"], id.as_str());
    assert_eq!(items[0]["commit"], head.trim());
    assert!(!listed.stdout.contains("deleteToken"));
}

#[test]
fn a_repository_with_no_commit_and_a_record_that_cannot_be_written() {
    // 14c, "Tests", 6.
    let service = Service::start();
    let repo = TestRepo::new();
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("src/lib.rs", "pub fn f() {}\n");
    let ran = run(&repo, &["share", "--service", &service.origin()]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(
        ran.stdout.lines().next(),
        Some("Shared the map of repo, with no commit yet.")
    );
    let listed = run(&repo, &["share", "--list"]);
    let columns: Vec<&str> = listed.stdout.split("  ").collect();
    assert_eq!(columns[2], "-", "{}", listed.stdout);
    // The file of the lock is a folder: the record cannot be written.
    let lock = record_file(&repo).with_file_name("shares.json.lock");
    fs::remove_file(&lock).expect("the lock file");
    fs::create_dir(&lock).expect("a folder");
    for json_flag in [false, true] {
        let mut args = vec!["share", "--service"];
        let origin = service.origin();
        args.push(&origin);
        if json_flag {
            args.push("--json");
        }
        let ran = run(&repo, &args);
        assert_eq!(ran.code, Some(0), "{}", ran.stderr);
        let warning = ran.stderr.lines().next().expect("a warning");
        assert!(
            warning.starts_with(
                "ikarita: the share was made, but this computer could not record its delete key ("
            ),
            "{warning}"
        );
        let date = warning
            .strip_suffix('.')
            .and_then(|rest| rest.rsplit_once("). It cannot be deleted before it stops on "))
            .map(|(_, date)| date)
            .expect("the end of the warning");
        assert_eq!(date.len(), 10, "{warning}");
        if json_flag {
            let result = json(&ran.stdout)["share"].clone();
            assert_eq!(result["recorded"], false);
            assert_eq!(result["warnings"][0]["code"], "record-not-written");
        } else {
            let stops = ran.stdout.lines().nth(3).expect("line 4");
            assert!(
                stops.starts_with("The link stops on ") && stops.ends_with(" (UTC)."),
                "{stops}"
            );
        }
    }
}

fn seconds(text: &str) -> i64 {
    let number = |from: usize, to: usize| text[from..to].parse::<i64>().expect("a number");
    let (year, month, day) = (number(0, 4), number(5, 7), number(8, 10));
    let shifted = if month <= 2 { year - 1 } else { year };
    let era = shifted.div_euclid(400);
    let of_era = shifted.rem_euclid(400);
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days = era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468;
    days * 86_400 + number(11, 13) * 3600 + number(14, 16) * 60 + number(17, 19)
}

fn sha256_hex(text: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
