//! `open` in a terminal (23b): the local server serves the
//! page with the flag `served`, saves a description, and stops with exit
//! code 0 on SIGTERM. The variable `IKARITA_TEST_TERMINAL` stands for a
//! terminal; `CI` keeps the browser closed.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};

use super::harness::TestRepo;

/// A served command. It ends with the test, also when an assertion fails:
/// else the server waits for ever with no parent.
struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        // After `stop` the child is gone, and both calls do nothing.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The served command, started; gives the child and its first two lines.
fn start(repo: &TestRepo, args: &[&str]) -> (Server, String, String) {
    let mut child = Server(
        repo.command(args)
            .env("IKARITA_TEST_TERMINAL", "1")
            .env("CI", "true")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the binary starts"),
    );
    let mut out = BufReader::new(child.0.stdout.take().expect("stdout"));
    let mut first = String::new();
    let mut second = String::new();
    out.read_line(&mut first).expect("a line");
    out.read_line(&mut second).expect("a line");
    (child, first, second)
}

/// One request to the server; gives the whole answer.
fn ask(port: &str, request: &str) -> String {
    let mut stream = TcpStream::connect(format!("127.0.0.1:{port}")).expect("connect");
    stream.write_all(request.as_bytes()).expect("write");
    let mut text = String::new();
    stream.read_to_string(&mut text).expect("read");
    text
}

/// Stops the child with SIGTERM; gives its exit code.
fn stop(mut child: Server) -> Option<i32> {
    let status = Command::new("/bin/kill")
        .args(["-TERM", &child.0.id().to_string()])
        .status()
        .expect("kill runs");
    assert!(status.success());
    child.0.wait().expect("the exit").code()
}

#[test]
fn open_in_a_terminal_serves_the_page_and_saves_a_description() {
    let repo = TestRepo::with_example("js-imports");
    let (child, first, second) = start(&repo, &["open"]);
    let repository = repo
        .root
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    let prefix = "The browser could not be opened. Open the map of ";
    assert!(
        first.starts_with(&format!("{prefix}{repository} at: http://127.0.0.1:")),
        "{first}"
    );
    assert_eq!(
        second,
        "The page can save the descriptions that you edit. Stop with Ctrl+C.\n"
    );
    let port = first
        .trim_end()
        .rsplit(':')
        .next()
        .expect("a port")
        .trim_end_matches('/')
        .to_owned();
    let page = ask(
        &port,
        &format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"),
    );
    assert!(
        page.starts_with("HTTP/1.1 200 OK\r\n"),
        "{}",
        &page[..200.min(page.len())]
    );
    assert!(page.contains("connect-src 'self'"));
    assert!(page.contains("\"snapshot\":10"));
    assert!(page.contains("\"served\":true"));
    assert!(page.contains(
        "\"descriptionFiles\":{\"js-app:.\":[\"docs/ikarita/descriptions/js-app/@root.toml\",\"none\",false]}"
    ));
    let key_at = page
        .find("name=\"ikarita-key\" content=\"")
        .expect("the key")
        + 28;
    let key = &page[key_at..key_at + 64];
    let body = r#"{"part":"js-app:.","text":"The shop.","base":"none"}"#;
    let saved = ask(
        &port,
        &format!(
            "POST /description HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://127.0.0.1:{port}\r\nX-Ikarita-Key: {key}\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        ),
    );
    assert!(saved.starts_with("HTTP/1.1 200 OK\r\n"), "{saved}");
    assert!(
        repo.read("docs/ikarita/descriptions/js-app/@root.toml")
            .contains("text = \"The shop.\"")
    );
    assert_eq!(stop(child), Some(0));
}

#[test]
fn open_with_json_or_no_terminal_writes_one_file() {
    let repo = TestRepo::with_example("js-imports");
    let ran = repo.run(&["open", "--json"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.stdout.contains("\"mode\": \"local\"") || ran.stdout.contains("\"mode\":\"local\"")
    );
}

#[test]
fn the_served_page_of_an_older_map_names_its_version_and_the_note_is_printed() {
    let repo = TestRepo::with_example("js-imports");
    assert_eq!(repo.run(&["map"]).code, Some(0));
    let readme = repo.read("docs/ikarita/README.md").replace(
        &format!("x-ikarita-version: \"{}\"", env!("CARGO_PKG_VERSION")),
        "x-ikarita-version: \"0.0.1\"",
    );
    repo.write("docs/ikarita/README.md", &readme);
    repo.commit_all();
    let mut child = Server(
        repo.command(&["open"])
            .env("IKARITA_TEST_TERMINAL", "1")
            .env("CI", "true")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the binary starts"),
    );
    let mut first = String::new();
    BufReader::new(child.0.stdout.take().expect("stdout"))
        .read_line(&mut first)
        .expect("a line");
    let port = first.trim_end().rsplit(':').next().expect("a port");
    let port = port.trim_end_matches('/');
    let page = ask(
        port,
        &format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"),
    );
    assert!(page.contains("<meta name=\"ikarita-map-older\" content=\"0.0.1\">"));
    let mut stderr = child.0.stderr.take().expect("stderr");
    assert_eq!(stop(child), Some(0));
    let mut errors = String::new();
    stderr.read_to_string(&mut errors).expect("stderr");
    assert!(
        errors.contains("ikarita: the map was made by ikarita 0.0.1, and this is ikarita "),
        "{errors}"
    );
}
