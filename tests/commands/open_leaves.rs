//! `open` with no terminal (23c, D1021): its server continues after the
//! command, one for each repository, and stops by itself. A stand-in for the
//! browser asks for the page one time.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::harness::TestRepo;
use super::open::{browser_log, fake_browser, pages_folder};
use super::served::{place_of, start, stop};

/// The stand-in asks for the page, as a browser does.
const ASKS: &str = "curl -s -L -o /dev/null \"$1\"";

/// A port of the system for the servers of this test. The usual ports are the
/// same for each test, so another test could take a port that is free for a
/// moment, between the old server and the new one.
const OWN_PORT: &str = "IKARITA_TEST_OWN_PORT";

/// A server that continues. A test that fails leaves no process.
struct Left {
    address: String,
    pid: u64,
    page: String,
}

impl Drop for Left {
    fn drop(&mut self) {
        if self.runs() {
            let _ = self.signal("-KILL");
        }
    }
}

impl Left {
    /// `open --json` with a quiet time, and the result.
    fn open(repo: &TestRepo, quiet: &str) -> (Left, Value) {
        let path = fake_browser(repo, ASKS);
        let quiet = OsString::from(quiet);
        let own = OsString::from("1");
        let env = [
            ("PATH", &path),
            ("IKARITA_TEST_QUIET_MS", &quiet),
            (OWN_PORT, &own),
        ];
        // `output` waits for the end of both streams: the server has none.
        let ran = repo.run_with(&["open", "--json", "view=change"], &env);
        assert_eq!(ran.code, Some(0), "{}", ran.stderr);
        let document: Value = serde_json::from_str(&ran.stdout).expect("JSON");
        let open = document["open"].clone();
        let left = Left {
            address: open["address"].as_str().expect("an address").to_owned(),
            pid: open["server"]["pid"].as_u64().expect("a process"),
            page: open["page"].as_str().expect("a page").to_owned(),
        };
        (left, open)
    }

    fn signal(&self, signal: &str) -> bool {
        let mut kill = Command::new("/bin/kill");
        kill.args([signal, &self.pid.to_string()]);
        kill.stderr(Stdio::null())
            .status()
            .expect("kill runs")
            .success()
    }

    fn runs(&self) -> bool {
        self.signal("-0")
    }

    /// Waits until the process is gone; false when it stays.
    fn ends(&self, most: Duration) -> bool {
        let started = Instant::now();
        while self.runs() {
            if started.elapsed() > most {
                return false;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        true
    }

    /// The answer to a request with these headers.
    fn ask(&self, path: &str, headers: &str) -> String {
        let place = place(&self.address);
        let mut stream = TcpStream::connect(&place).expect("the server listens");
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: {place}\r\n{headers}\r\n"
        )
        .expect("a request");
        let mut text = String::new();
        stream.read_to_string(&mut text).expect("an answer");
        text
    }

    /// The header with the key of the page.
    fn key(&self) -> String {
        let page = self.ask(&place_of(&self.address).1, "");
        let key = page.split("name=\"ikarita-key\" content=\"").nth(1);
        format!("X-Ikarita-Key: {}\r\n", &key.expect("the key")[..64])
    }
}

/// The host and the port of an address.
fn place(address: &str) -> String {
    format!("127.0.0.1:{}", place_of(address).0)
}

const SOON: Duration = Duration::from_secs(10);

#[test]
fn an_agent_gets_the_page_of_the_server_which_stops_by_itself() {
    let repo = TestRepo::with_example("rust-one-crate");
    repo.write("later.rs", "// Later.\n");
    repo.commit_all();
    let before = repo.git(&["status", "--porcelain"]);
    let (left, open) = Left::open(&repo, "2000");
    assert_eq!(open["browser"], true);
    assert_eq!(open["server"]["stopsAfterMinutes"], 30);
    assert_eq!(open["server"]["stopNow"], format!("kill {}", left.pid));
    assert_eq!(repo.git(&["status", "--porcelain"]), before);
    // The list of the commits, which no page in a file has.
    let key = left.key();
    let reasons = left.ask("/reasons", &key);
    assert!(reasons.contains("\"commits\":[{"), "{reasons}");
    assert!(left.ask("/here", &key).starts_with("HTTP/1.1 204"));
    assert!(left.ask("/here", "").starts_with("HTTP/1.1 403"));
    // Only this user can read the port and the key.
    let file = std::path::Path::new(&left.page).with_extension("server");
    let mode = file.metadata().expect("the file").permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    // An open page keeps the server; then it stops and forgets its file.
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(4) {
        assert!(left.ask("/here", &key).starts_with("HTTP/1.1 204"));
        std::thread::sleep(Duration::from_millis(300));
    }
    assert!(left.ends(SOON), "the server stays");
    assert!(!file.exists());
    let page = std::fs::read_to_string(&left.page).expect("the page in a file");
    assert!(!page.contains("\"served\":true"));
}

#[test]
fn the_words_say_where_it_is_and_how_to_stop_it() {
    let repo = TestRepo::with_example("rust-one-crate");
    let path = fake_browser(&repo, ASKS);
    let ran = repo.run_with(&["open"], &[("PATH", &path)]);
    let lines: Vec<&str> = ran.stdout.lines().collect();
    let address = lines[0].strip_prefix("Opened the map of repo in the browser: ");
    let pid = lines[2].strip_prefix("Its server continues after this command. It stops by itself 30 minutes after the last page closed. To stop it now: kill ");
    let left = Left {
        address: address.expect("the address").to_owned(),
        pid: pid.expect("the command").parse().expect("a number"),
        page: String::new(),
    };
    assert_eq!(lines.len(), 3);
    let log = browser_log(&repo).expect("the browser started");
    assert_eq!(place(&log), place(&left.address));
    assert!(left.signal("-TERM"));
    assert!(left.ends(SOON), "the server stays");
}

#[test]
fn a_new_open_replaces_the_server_of_its_repository_only() {
    let (one, two) = (
        TestRepo::with_example("rust-one-crate"),
        TestRepo::with_example("rust-one-crate"),
    );
    // A person has the map of the same repository in a terminal.
    let (person, first, _) = start(&one, &["open"], &[]);
    let (old, _) = Left::open(&one, "20000");
    let (other, _) = Left::open(&two, "20000");
    assert_ne!(old.address, other.address);
    let key = old.key();
    let (new, _) = Left::open(&one, "20000");
    assert!(old.ends(SOON), "the old server stays");
    // The new map is on the same port, and the system gives each other server
    // another one: a page of before learns that a new map is there.
    assert_eq!(place(&new.address), place(&old.address));
    assert!(
        new.ask(&place_of(&old.address).1, "")
            .starts_with("HTTP/1.1 403")
    );
    assert!(new.ask("/here", &key).starts_with("HTTP/1.1 403"));
    assert!(other.runs() && new.runs());
    TcpStream::connect(place(&first)).expect("it stays");
    assert_eq!(stop(person), Some(0));
    for left in [new, other] {
        assert!(left.signal("-TERM"));
        assert!(left.ends(SOON), "a server stays");
    }
}

#[test]
fn with_no_request_of_a_browser_nothing_continues() {
    let repo = TestRepo::with_example("rust-one-crate");
    let path = fake_browser(&repo, "exit 0");
    let wait = OsString::from("300");
    let own = OsString::from("1");
    let env = [
        ("PATH", &path),
        ("IKARITA_TEST_BROWSER_MS", &wait),
        (OWN_PORT, &own),
    ];
    let ran = repo.run_with(&["open", "--json"], &env);
    let open = &serde_json::from_str::<Value>(&ran.stdout).expect("JSON")["open"];
    assert_eq!(
        (&open["address"], &open["server"]),
        (&Value::Null, &Value::Null)
    );
    assert!(std::path::Path::new(open["page"].as_str().expect("a page")).is_file());
    // The browser got the address, then the file.
    let log = browser_log(&repo).expect("the browser started");
    let address = log.lines().next().expect("an address");
    let place = place(address);
    assert!(TcpListener::bind(&place).is_ok(), "{place} has a server");
    let names = std::fs::read_dir(pages_folder(&repo)).expect("the pages");
    assert_eq!(names.count(), 1);
}

/// A person who stops the command while the browser starts wants no server.
#[test]
fn a_command_that_is_stopped_leaves_nothing() {
    let repo = TestRepo::with_example("rust-one-crate");
    let path = fake_browser(&repo, "exit 0");
    let mut command = repo.command(&["open", "--json"]);
    command
        .env("PATH", &path)
        .env("IKARITA_TEST_BROWSER_MS", "2000");
    let mut child = command.stdout(Stdio::null()).spawn().expect("it starts");
    let started = Instant::now();
    let address = loop {
        if let Some(log) = browser_log(&repo).filter(|log| log.ends_with('\n')) {
            break log;
        }
        assert!(started.elapsed() < Duration::from_secs(20), "no browser");
        std::thread::sleep(Duration::from_millis(20));
    };
    child.kill().expect("it stops");
    child.wait().expect("it stops");
    let place = place(&address);
    while TcpListener::bind(&place).is_err() {
        assert!(started.elapsed() < Duration::from_secs(20), "it stays");
        std::thread::sleep(Duration::from_millis(50));
    }
    // It opened no file after that.
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(browser_log(&repo), Some(address));
}

/// A test with no stand-in fails and opens nothing.
#[test]
fn a_test_never_opens_the_browser_of_the_person() {
    let repo = TestRepo::with_example("rust-one-crate");
    let bin = repo.folder().join("tmp/real");
    std::fs::create_dir_all(&bin).expect("a folder");
    for program in ["open", "xdg-open"] {
        let path = bin.join(program);
        std::fs::write(&path, "#!/bin/sh\nexit 0\n").expect("a program");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("a mode");
    }
    let mut path = bin.into_os_string();
    path.push(":");
    path.push(super::harness::path_without_tool());
    let ran = repo.run_with(&["open", "--json"], &[("PATH", &path)]);
    assert_eq!(ran.code, Some(101));
    assert!(
        ran.stderr
            .contains("A test must not open the browser of the person: put a stand-in")
    );
}
