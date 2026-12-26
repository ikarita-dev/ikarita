//! Edit, Save and Commit of a description through the local server of `open` (29c), on a real repository with the hooks: the rules of 23b for the two routes, the revision of the file, the refusals, and the one file of the commit.

use std::io::{BufRead, BufReader, Read, Write as _};
use std::net::TcpStream;
use std::process::{Child, Stdio};

use serde_json::{Value, json};

use super::describe::{FILE, describe, with_alpha};
use super::support::{Fresh, write_script};

const ALPHA: &str = "module:shop-notes::alpha";
const BIG: usize = 16 * 1024;

/// The server of `open` on a repository; it stops when it is dropped.
struct Page {
    child: Child,
    port: String,
    path: String,
    key: String,
}

impl Drop for Page {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Page {
    fn open(fresh: &Fresh) -> Page {
        Page::open_without(fresh, &[])
    }

    /// The page of a server whose environment lacks some variables. No
    /// browser opens: the programs that open one do nothing.
    fn open_without(fresh: &Fresh, variables: &[&str]) -> Page {
        for program in ["open", "xdg-open"] {
            write_script(
                &fresh.repo.folder().join("bin").join(program),
                "# A stand-in.\nexit 1",
            );
        }
        let mut command = fresh.program("ikarita", fresh.root(), &["open"]);
        for name in variables {
            command.env_remove(name);
        }
        let mut child = command
            .env("IKARITA_TEST_TERMINAL", "1")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the binary starts");
        let mut first = String::new();
        BufReader::new(child.stdout.take().expect("stdout"))
            .read_line(&mut first)
            .expect("a line");
        let (_, rest) = first.trim_end().rsplit_once(':').expect("a port");
        let (port, path) = rest.split_once('/').expect("a path");
        let (port, path) = (port.to_owned(), format!("/{path}"));
        let mut page = Page {
            child,
            port,
            path,
            key: String::new(),
        };
        let text = page.html();
        let key = text.split("name=\"ikarita-key\" content=\"").nth(1);
        page.key = key.expect("the key")[..64].to_owned();
        page
    }

    fn ask(&self, head: &str, body: &str) -> (u16, String) {
        let mut stream = TcpStream::connect(format!("127.0.0.1:{}", self.port)).expect("connect");
        let request = format!(
            "{head} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Length: {}\r\n\r\n{body}",
            self.port,
            body.len()
        );
        // A request over a limit gets no answer.
        let _ = stream.write_all(request.as_bytes());
        let mut bytes = Vec::new();
        let _ = stream.read_to_end(&mut bytes);
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let status = text.get(9..12).and_then(|status| status.parse().ok());
        let body = text.split_once("\r\n\r\n").map_or("", |(_, body)| body);
        (status.unwrap_or(0), body.to_owned())
    }

    fn html(&self) -> String {
        self.ask(&format!("GET {}", self.path), "").1
    }

    /// The data of the page now.
    fn data(&self) -> Value {
        let text = self.html();
        let start = text.find("{\"snapshot\"").expect("the data");
        let end = start + text[start..].find("</script>").expect("the end");
        serde_json::from_str(&text[start..end]).expect("JSON")
    }

    fn post(&self, path: &str, body: &Value, more: &str) -> (u16, Value) {
        let head = format!("POST {path}");
        let mut stream = TcpStream::connect(format!("127.0.0.1:{}", self.port)).expect("connect");
        let body = body.to_string();
        let request = format!(
            "{head} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nX-Ikarita-Key: {}\r\n{more}Content-Length: {}\r\n\r\n{body}",
            self.port,
            self.key,
            body.len()
        );
        let _ = stream.write_all(request.as_bytes());
        let mut bytes = Vec::new();
        let _ = stream.read_to_end(&mut bytes);
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let status = text.get(9..12).and_then(|status| status.parse().ok());
        let body = text.split_once("\r\n\r\n").map_or("", |(_, body)| body);
        (
            status.unwrap_or(0),
            serde_json::from_str(body).unwrap_or(Value::Null),
        )
    }

    fn save(&self, part: &str, text: &str, base: &str) -> (u16, Value) {
        let body = json!({ "part": part, "text": text, "base": base });
        self.post("/description", &body, "")
    }

    fn commit(&self, part: &str) -> (u16, Value) {
        self.post("/commit", &json!({ "part": part }), "")
    }
}

/// The file and the revision of the App in the data of the page.
fn revision(data: &Value) -> (String, String) {
    let file = &data["descriptionFiles"]["crate:shop-notes"];
    let text = |at: usize| file[at].as_str().expect("a text").to_owned();
    (text(0), text(1))
}

#[test]
fn save_writes_one_entry_and_never_over_a_newer_text() {
    let fresh = with_alpha();
    fresh.git(&["config", "user.name", "Ada"]);
    let page = Page::open(&fresh);
    let (file, base) = revision(&page.data());
    assert_eq!((file.as_str(), base.as_str()), (FILE, "none"));
    let text = "Counts <b>notes</b>. It is \"fast\".\n\n[a]\nb = '''";
    let (status, saved) = page.save(ALPHA, text, &base);
    assert_eq!(status, 200, "{saved}");
    assert_eq!(saved["file"], FILE);
    assert_eq!(saved["description"]["summary"], "Counts <b>notes</b>.");
    let entry = &saved["description"]["descriptionFile"];
    assert_eq!(entry["text"], text);
    assert_eq!(entry["by"], "human:Ada");
    assert_eq!(entry["codeChanged"], false);
    // A reload shows the text, as data: no `<` starts a tag.
    let html = page.html();
    assert!(!html.contains("<b>notes"), "the text is no HTML");
    assert_eq!(revision(&page.data()).1, saved["revision"]);
    // Two saves in a row, with the new revision.
    let next = saved["revision"].as_str().expect("a revision").to_owned();
    let (status, saved) = page.save(ALPHA, "Second.", &next);
    assert_eq!(status, 200, "{saved}");
    // An agent writes; the page is old now.
    describe(&fresh, "src/alpha.rs", "Of an agent.");
    let before = fresh.repo.read(FILE);
    let old = saved["revision"].as_str().expect("a revision");
    let (status, refused) = page.save(ALPHA, "Third.", old);
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["entry"]["text"], "Of an agent.");
    let words = refused["error"]["message"].as_str().expect("words");
    assert!(
        words.starts_with("Someone changed this description file"),
        "{words}"
    );
    assert_eq!(fresh.repo.read(FILE), before);
    // After a reload, the text of the agent is there and Save works.
    let data = page.data();
    assert!(data.to_string().contains("Of an agent."));
    assert_eq!(page.save(ALPHA, "Third.", &revision(&data).1).0, 200);
}

#[test]
fn the_two_routes_keep_the_rules_of_the_server() {
    let fresh = with_alpha();
    let page = Page::open(&fresh);
    let good = json!({ "part": ALPHA, "text": "A.", "base": "none" });
    for path in ["/description", "/commit"] {
        for origin in ["http://evil.example", "null", "http://localhost:1"] {
            let (status, _) = page.post(path, &good, &format!("Origin: {origin}\r\n"));
            assert_eq!(status, 403, "{path} {origin}");
        }
        let (status, _) = page.ask(&format!("POST {path}"), &good.to_string());
        assert_eq!(status, 403, "no key");
        let (status, _) = page.ask(&format!("OPTIONS {path}"), "");
        assert_eq!(status, 405);
        // No path from the page: only the name of a part of the map.
        for part in ["module:none", "../../etc/passwd", FILE, "", "src/alpha.rs"] {
            let body = json!({ "part": part, "text": "A.", "base": "none", "file": "x" });
            assert_eq!(page.post(path, &body, "").0, 404, "{path} {part}");
        }
        let long = json!({ "part": ALPHA, "text": "a".repeat(BIG), "base": "none" });
        assert_eq!(page.post(path, &long, "").0, 0, "no answer");
    }
    for (text, rule) in [
        ("", "Write at least one sentence."),
        ("Bell \u{7}.", "Remove the control characters."),
        (&"a".repeat(2_001)[..], "Use at most 2 000 bytes."),
    ] {
        let (status, refused) = page.save(ALPHA, text, "none");
        assert_eq!((status, &refused["error"]["message"]), (400, &json!(rule)));
    }
    assert_eq!(page.post("/description", &json!([1]), "").0, 400);
    assert_eq!(fresh.status(), "");
    let origin = format!("Origin: http://127.0.0.1:{}\r\n", page.port);
    assert_eq!(page.post("/description", &good, &origin).0, 200);
}

#[test]
fn commit_takes_only_the_file_and_the_pages() {
    let fresh = with_alpha();
    let page = Page::open(&fresh);
    let head = fresh.rev("HEAD");
    let (status, refused) = page.commit(ALPHA);
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["error"]["code"], "nothing-to-commit");
    assert_eq!(page.save(ALPHA, "Counts the notes.", "none").0, 200);
    // Another staged file, and a change of code that is not staged.
    fresh.repo.write("notes.txt", "mine\n");
    fresh.git(&["add", "notes.txt"]);
    fresh.repo.write("src/main.rs", "fn main() {}\n// mine\n");
    // A hook of the person stops the commit: the file stays saved and
    // unknown to git, as before.
    let kept = fresh.root().join(".git/hooks/commit-msg");
    write_script(&kept, "echo 'say why' >&2\nexit 1");
    let (status, refused) = page.commit(ALPHA);
    assert_eq!(status, 500, "{refused}");
    assert_eq!(
        refused["error"]["message"],
        "A git hook stopped the commit:"
    );
    assert!(refused["error"]["lines"].to_string().contains("say why"));
    let status_lines = fresh.status();
    assert!(
        status_lines.contains(&format!("?? {FILE}\n")),
        "{status_lines}"
    );
    assert!(status_lines.contains("A  notes.txt\n"), "{status_lines}");
    std::fs::remove_file(&kept).expect("the hook");
    let (status, made) = page.commit(ALPHA);
    assert_eq!(status, 200, "{made}");
    let commit = fresh.rev("HEAD");
    assert_eq!(made["commit"], commit);
    assert_eq!(
        made["message"],
        format!("Committed as {}: docs: describe alpha.", &commit[..7])
    );
    assert_eq!(fresh.rev("HEAD~1"), head);
    let files = fresh.git(&["show", "--name-only", "--format=%s", "HEAD"]);
    assert_eq!(
        files,
        format!(
            "docs: describe alpha\n\ndocs/ikarita/README.md\ndocs/ikarita/crate/shop-notes.md\ndocs/ikarita/crate/shop-notes/alpha.md\n{FILE}\n"
        )
    );
    assert!(fresh.right("HEAD"));
    assert_eq!(fresh.status(), "A  notes.txt\n M src/main.rs\n");
}

#[test]
fn commit_says_why_it_cannot_run() {
    let fresh = with_alpha();
    let page = Page::open(&fresh);
    let (_, saved) = page.save(ALPHA, "Counts the notes.", "none");
    let base = saved["revision"].as_str().expect("a revision");
    // A merge waits.
    let merge = fresh.root().join(".git/MERGE_HEAD");
    std::fs::write(&merge, format!("{}\n", fresh.rev("HEAD"))).expect("a file");
    let (status, refused) = page.commit(ALPHA);
    assert_eq!(status, 409);
    assert_eq!(
        refused["error"]["message"],
        "A merge is in progress. Commit the description file with the merge."
    );
    std::fs::remove_file(&merge).expect("the file");
    // A conflict in the file: no commit, and no Save over it.
    let good = fresh.repo.read(FILE);
    fresh.repo.write(FILE, &format!("{good}<<<<<<< ours\n"));
    let (status, refused) = page.commit(ALPHA);
    assert_eq!(status, 409, "{refused}");
    let words = refused["error"]["message"].as_str().expect("words");
    assert!(words.contains("merge conflict"), "{words}");
    assert_eq!(page.save(ALPHA, "Over.", base).0, 409);
    assert!(fresh.repo.read(FILE).contains("<<<<<<<"));
    fresh.repo.write(FILE, &good);
    // On no branch: the commit is made, and the page says it.
    fresh.git(&["checkout", "-q", "--detach"]);
    let (status, made) = page.commit(ALPHA);
    assert_eq!(status, 200, "{made}");
    let words = made["message"].as_str().expect("words");
    assert!(words.ends_with(" You are not on a branch."), "{words}");
}

#[test]
fn a_person_with_no_name_in_git_gets_the_two_commands() {
    let fresh = with_alpha();
    fresh.git(&["config", "user.useConfigOnly", "true"]);
    let names = ["NAME", "EMAIL"];
    let names: Vec<String> = ["AUTHOR", "COMMITTER"]
        .iter()
        .flat_map(|who| names.map(|what| format!("GIT_{who}_{what}")))
        .collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let page = Page::open_without(&fresh, &names);
    let (status, saved) = page.save(ALPHA, "Counts the notes.", "none");
    assert_eq!(status, 200, "{saved}");
    assert_eq!(saved["description"]["descriptionFile"]["by"], "human");
    let (status, refused) = page.commit(ALPHA);
    assert_eq!(status, 500, "{refused}");
    assert_eq!(refused["error"]["code"], "commit-identity");
    assert!(fresh.status().contains(&format!("?? {FILE}\n")));
}
