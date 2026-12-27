//! What the local server of `open` does before its lines and after the page is
//! there (23b, 13a).

use std::io::{BufRead, BufReader};
use std::process::Stdio;
use std::time::{Duration, Instant};

use super::harness::TestRepo;
use super::open::{browser_log, fake_browser};
use super::served::{Server, ask, place_of, stop};

/// On a computer with no desktop, the program that opens the page is the browser
/// itself: it stays, and asks for the page before the tool prints its lines.
#[test]
fn the_page_answers_while_the_program_of_the_browser_stays() {
    let repo = TestRepo::with_example("js-imports");
    let path = fake_browser(&repo, "sleep 8");
    let child = repo
        .command(&["open"])
        .env("IKARITA_TEST_TERMINAL", "1")
        .env("PATH", path)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let mut child = Server(child.expect("the binary starts"));
    let start = Instant::now();
    let log = loop {
        if let Some(log) = browser_log(&repo).filter(|log| log.ends_with('\n')) {
            break log;
        }
        assert!(start.elapsed() < Duration::from_secs(30), "no browser");
        std::thread::sleep(Duration::from_millis(20));
    };
    let asked = Instant::now();
    let (port, ticket) = place_of(&log);
    let get = |path: &str| format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n");
    let answer = ask(&port, &get(&ticket));
    assert!(answer.starts_with("HTTP/1.1 303"), "{answer}");
    assert!(asked.elapsed() < Duration::from_secs(3));
    // The lines come when the tool knows that the browser is open.
    let mut line = String::new();
    let mut out = BufReader::new(child.0.stdout.take().expect("stdout"));
    out.read_line(&mut line).expect("a line");
    assert!(line.starts_with("Opened the map of "), "{line}");
    assert_eq!(stop(child), Some(0));
}
