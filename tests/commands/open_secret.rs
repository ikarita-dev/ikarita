//! Only the person who ran `open` gets the map of the local server (23c,
//! D1022): another account of the computer can find the port, and it can see
//! the arguments of each program.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::Command;

use serde_json::Value;

use super::harness::TestRepo;
use super::open::{browser_log, fake_browser};
use super::served::{start, stop};

/// The answer to `GET` of an address or of a path of its server.
fn get(address: &str, path: Option<&str>) -> String {
    let rest = address.strip_prefix("http://").expect("an address");
    let (place, own) = rest.split_once('/').expect("a path");
    let own = format!("/{own}");
    let mut stream = TcpStream::connect(place).expect("the server listens");
    let path = path.unwrap_or(&own);
    write!(stream, "GET {path} HTTP/1.1\r\nHost: {place}\r\n\r\n").expect("a request");
    let mut text = String::new();
    stream.read_to_string(&mut text).expect("an answer");
    text
}

/// Each address without the secret gives a page with no data.
fn assert_closed(address: &str) {
    for path in [
        "/",
        "/?a=1",
        "/map/",
        "/map/00112233445566778899aabbccddeeff",
    ] {
        let answer = get(address, Some(path));
        assert!(
            answer.starts_with("HTTP/1.1 403 "),
            "{path}: {}",
            &answer[..60]
        );
        assert!(answer.contains("ikarita open"), "{answer}");
        for data in ["ikarita-key", "\"parts\"", "rust-one-crate", "repo"] {
            assert!(!answer.contains(data), "{path}: {data}");
        }
        assert!(answer.len() < 1500, "{}", answer.len());
    }
}

#[test]
fn the_server_of_a_terminal_gives_the_map_only_at_its_address() {
    let repo = TestRepo::with_example("rust-one-crate");
    let (child, first, _) = start(&repo, &["open"], &[]);
    let address = first.trim_end().rsplit(' ').next().expect("an address");
    assert_closed(address);
    // A reload and a copy of the address work.
    for _ in 0..2 {
        let page = get(address, None);
        assert!(page.starts_with("HTTP/1.1 200 "), "{}", &page[..60]);
        assert!(page.contains("name=\"ikarita-key\""));
    }
    assert_eq!(stop(child), Some(0));
}

#[test]
fn the_program_that_opens_the_browser_never_shows_the_address() {
    let repo = TestRepo::with_example("rust-one-crate");
    let path = fake_browser(&repo, "curl -s -L -o /dev/null \"$1\"");
    let quiet = OsString::from("20000");
    let env = [("PATH", &path), ("IKARITA_TEST_QUIET_MS", &quiet)];
    let ran = repo.run_with(&["open", "--json"], &env);
    let open = &serde_json::from_str::<Value>(&ran.stdout).expect("JSON")["open"];
    let address = open["address"].as_str().expect("an address");
    let secret = address.rsplit('/').next().expect("a secret");
    let log = browser_log(&repo).expect("the browser started");
    // The process list had the address of the log, which worked one time.
    let shown = log.trim();
    let used = get(shown, None);
    let page = get(address, None);
    let kill = Command::new("/bin/kill")
        .arg(open["server"]["pid"].to_string())
        .status();
    assert!(kill.expect("kill runs").success());
    assert_eq!(secret.len(), 64, "{address}");
    assert!(!log.contains(secret) && log.lines().count() == 1, "{log}");
    assert!(used.starts_with("HTTP/1.1 403 "), "{}", &used[..60]);
    assert!(!used.contains(secret));
    assert!(page.starts_with("HTTP/1.1 200 "), "{}", &page[..60]);
}
