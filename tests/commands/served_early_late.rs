//! What the local server of `open` does before its lines and after the page is
//! there (23b, 13a).

use std::io::{BufRead, BufReader};
use std::process::Stdio;
use std::time::{Duration, Instant};

use super::harness::TestRepo;
use super::open::{browser_log, fake_browser};
use super::served::{Server, ask, place_of, start, stop};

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

/// The next `open` after a commit compares with the look of this page, so its
/// map is ready, and it is the map of the commit, not of the working folder.
#[test]
fn the_server_keeps_the_map_of_head_for_the_next_open() {
    let repo = TestRepo::with_example("js-imports");
    let head = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    repo.write("src/not-committed.ts", "// Not committed.\nexport {};\n");
    let folder = format!(".git/ikarita/cache/{}", env!("CARGO_PKG_VERSION"));
    let file = repo.root.join(folder).join(format!("{head}.json"));
    let (child, address, _) = start(&repo, &["open"], &[]);
    let (port, page) = place_of(&address);
    let get = |path: &str, more: &str| {
        ask(
            &port,
            &format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n{more}\r\n"),
        )
    };
    let html = get(&page, "");
    // The page is not there yet for the person: nothing runs.
    std::thread::sleep(Duration::from_millis(500));
    assert!(!file.exists());
    // The first question of the page comes after its picture.
    let key = html
        .split("name=\"ikarita-key\" content=\"")
        .nth(1)
        .and_then(|rest| rest.get(..64))
        .expect("the key of the page");
    let answer = get("/reasons", &format!("X-Ikarita-Key: {key}\r\n"));
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    let begin = Instant::now();
    while !file.is_file() {
        assert!(begin.elapsed() < Duration::from_secs(30), "no map");
        std::thread::sleep(Duration::from_millis(20));
    }
    let map = std::fs::read_to_string(&file).expect("the map");
    assert!(map.contains("src/") && !map.contains("not-committed"));
    assert_eq!(stop(child), Some(0));
    let temporary = repo.folder().join("tmp");
    let names = std::fs::read_dir(temporary).expect("a folder").flatten();
    assert_eq!(names.count(), 0);
}
