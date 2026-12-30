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
pub struct Server(pub Child);

impl Drop for Server {
    fn drop(&mut self) {
        // After `stop` the child is gone, and both calls do nothing.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The served command, started, with more variables; gives the child and its first two lines.
pub fn start(repo: &TestRepo, args: &[&str], env: &[(&str, &str)]) -> (Server, String, String) {
    let mut child = Server(
        repo.command(args)
            .env("IKARITA_TEST_TERMINAL", "1")
            .env("CI", "true")
            .envs(env.iter().copied())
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

/// The port and the path of the page in a text that ends with its address.
pub fn place_of(text: &str) -> (String, String) {
    let (_, rest) = text
        .trim_end()
        .rsplit_once("127.0.0.1:")
        .expect("an address");
    let (port, path) = rest.split_once('/').expect("a path");
    (port.to_owned(), format!("/{path}"))
}

/// One request to the server; gives the whole answer.
pub fn ask(port: &str, request: &str) -> String {
    let mut stream = TcpStream::connect(format!("127.0.0.1:{port}")).expect("connect");
    stream.write_all(request.as_bytes()).expect("write");
    let mut text = String::new();
    stream.read_to_string(&mut text).expect("read");
    text
}

/// Stops the child with SIGTERM; gives its exit code.
pub fn stop(mut child: Server) -> Option<i32> {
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
    let (child, first, second) = start(&repo, &["open"], &[]);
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
    let (port, own) = place_of(&first);
    let page = ask(
        &port,
        &format!("GET {own} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"),
    );
    assert!(
        page.starts_with("HTTP/1.1 200 OK\r\n"),
        "{}",
        &page[..200.min(page.len())]
    );
    assert!(page.contains("connect-src 'self'"));
    assert!(page.contains("\"snapshot\":21"));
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

/// The messages of the commits are only in the answer of `/reasons`, and only
/// for the page with the key; no page and no file holds one (36a, D935).
#[test]
fn the_reasons_need_the_key_and_are_in_no_page() {
    let repo = TestRepo::with_example("js-imports");
    repo.write("new.js", "export const a = 1;\n");
    repo.commit_all();
    repo.git(&[
        "commit",
        "-q",
        "--amend",
        "--no-verify",
        "-m",
        "Keep the cart",
        "-m",
        "The cart was empty after a reload.",
    ]);
    repo.write("later.js", "export const b = 1;\n");
    let start_at = "view=change&commit=now";
    let ran = repo.run(&["open", "--out", "out.html", "--since", "HEAD~1", start_at]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let file = repo.read("out.html");
    let (child, first, _) = start(&repo, &["open", "--since", "HEAD~1", start_at], &[]);
    let (port, own) = place_of(&first);
    let get = |path: &str, more: &str| {
        ask(
            &port,
            &format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n{more}\r\n"),
        )
    };
    let page = get(&own, "");
    for text in [&file, &page] {
        assert!(!text.contains("Keep the cart") && !text.contains("empty after a reload"));
    }
    // The start of a page that leaves names no commit.
    assert!(page.contains("\"start\":\"view=change&commit=now\""));
    assert!(file.contains("\"start\":\"view=change\""));
    let key = page
        .split("name=\"ikarita-key\" content=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("the key");
    assert!(get("/reasons", "").starts_with("HTTP/1.1 403"));
    let reasons = get("/reasons", &format!("X-Ikarita-Key: {key}\r\n"));
    assert!(reasons.starts_with("HTTP/1.1 200"), "{reasons}");
    assert!(reasons.contains("\"body\":\"The cart was empty after a reload.\""));
    assert!(reasons.contains("\"files\":[\"new.js\"]"), "{reasons}");
    assert!(reasons.contains("\"later.js\""), "{reasons}");
    assert_eq!(stop(child), Some(0));
}

const LEND: &str = "    change(&state.db, Change::Lend { member, book }).await?;\n";
const LENT: &str =
    "    sqlx::query(\"INSERT INTO notices (member_id) VALUES ($1)\").execute(&state.db).await?;\n";

/// A library whose code of now writes one more table than its last commit.
fn library_that_writes_a_notice() -> TestRepo {
    let repo = TestRepo::with_example("rust-request-library");
    let tables = repo.read("migrations/0001_books.sql");
    let words = "-- What a member must read.\nCREATE TABLE notices (up bigint REFERENCES books, ";
    repo.write(
        "migrations/0001_books.sql",
        &tables.replace("CREATE TABLE notices (", words),
    );
    repo.commit_all();
    let loans = repo.read("src/loans/mod.rs");
    assert!(loans.contains(LEND));
    repo.write(
        "src/loans/mod.rs",
        &loans.replace(LEND, &format!("{LEND}{LENT}")),
    );
    repo
}

/// What is different for an address and the places of the tables are only in
/// the answers to the page with the key (36b, D966): a comment of a
/// migration can name a customer.
#[test]
fn the_differences_and_the_tables_are_in_no_page_and_in_no_file() {
    let repo = library_that_writes_a_notice();
    let since = ["--since", "HEAD~1"];
    let ran = repo.run(&["open", "--out", "out.html", since[0], since[1]]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    // With no terminal, and as JSON: this data is also the one of a share.
    let no_terminal = repo.run(&["open", since[0], since[1]]);
    assert_eq!(no_terminal.code, Some(0), "{no_terminal:?}");
    let path = no_terminal.stdout.split_whitespace();
    let path = path.map(|word| word.trim_end_matches('.'));
    let path = path.rev().find(|word| word.ends_with(".html"));
    let in_folder = std::fs::read_to_string(path.expect("the path of the page")).expect("a page");
    let json = repo.run(&["open", "--json", since[0], since[1]]);
    let (child, first, _) = start(&repo, &["open", since[0], since[1]], &[]);
    let get = page_of(&first);
    let page = get("/", false);
    for text in [&repo.read("out.html"), &in_folder, &json.stdout, &page] {
        for own in [
            "must read",
            "inDatabase",
            "LIMIT 20",
            "foreignKeys",
            "tables_made",
            "tablesMade",
            "sameWay",
            "noLonger",
            "makeDiffers",
        ] {
            assert!(!text.contains(own), "{own}");
        }
    }
    for own in ["/tables", "/differs/now"] {
        assert!(get(own, false).starts_with("HTTP/1.1 403"), "{own}");
    }
    let tables = get("/tables", true);
    assert!(
        tables.contains("\"text\":\"What a member must read.\""),
        "{tables}"
    );
    assert!(
        tables.contains(r#""foreignKeys":{"from":[],"joins":false,"open":false,"to":["books"]}"#),
        "{tables}"
    );
    assert!(
        tables.contains("\"line\":6,\"path\":\"migrations/0001_books.sql\""),
        "{tables}"
    );
    assert_eq!(stop(child), Some(0));
}

/// An agent works while the page is open: the answer stays the one of the
/// map that the page shows (36b, D968).
#[test]
fn a_change_after_the_start_is_not_mixed_with_the_map_of_the_start() {
    let repo = library_that_writes_a_notice();
    let head = repo.git(&["rev-parse", "HEAD"]);
    let (child, first, _) = start(&repo, &["open"], &[]);
    let get = page_of(&first);
    // The first answer comes after the code of the start is read.
    let other = get(&format!("/differs/{}", head.trim()), true);
    assert!(other.starts_with("HTTP/1.1 200"), "{other}");
    let loans = repo.read("src/loans/mod.rs");
    let later = loans
        .replace(LENT, "")
        .replace("    Ok(())", "    done();\n    Ok(())");
    repo.write(
        "src/loans/mod.rs",
        &format!("// one\nfn done() {{}}\n\n{later}"),
    );
    let now = get("/differs/now", true);
    assert!(now.contains("\"label\":\"POST /loans\""), "{now}");
    assert!(now.contains("\"name\":\"notices\""), "{now}");
    assert!(now.contains("\"sameWay\":[]"), "{now}");
    assert!(!now.contains("give_back"), "{now}");
    assert!(now.contains("\"made\":"), "{now}");
    assert_eq!(stop(child), Some(0));
}

/// A request for a path of the served page, with its key or with
/// none.
pub fn page_of(first: &str) -> impl Fn(&str, bool) -> String {
    let (port, own) = place_of(first);
    let get = move |path: &str, more: &str| {
        let path = if path == "/" { &own } else { path };
        ask(
            &port,
            &format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n{more}\r\n"),
        )
    };
    let page = get("/", "");
    let key = page.split("name=\"ikarita-key\" content=\"").nth(1);
    let key = key.and_then(|rest| rest.split('"').next());
    let key = format!("X-Ikarita-Key: {}\r\n", key.expect("the key"));
    move |path: &str, with_key: bool| get(path, if with_key { &key } else { "" })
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
    let (port, own) = place_of(&first);
    let page = ask(
        &port,
        &format!("GET {own} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"),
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
