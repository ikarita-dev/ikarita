//! The link to the map in the comment (37b, "The link"): the two forms of the
//! job file, and `comment --link` with a stand-in of the share service on
//! `127.0.0.1`. No test sends a map to another computer.

use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use ikarita_share::{Key, unlock};
use serde_json::Value;
use yaml_rust2::{Yaml, YamlLoader};

use super::comment_job::{MARK, bash, library, runner, script};
use super::harness::{Ran, TestRepo};

const FILE: &str = ".github/workflows/ikarita-comment.yml";
const ID: &str = "3q2-7wAAAAC-ASNFZ4mrzQ";
const COMMAND: &str =
    "\nTo see this change on the map, run `ikarita open --since main` in this branch.\n";

/// A stand-in that gives each request this answer; `{origin}` is its address.
struct Service {
    origin: String,
    sent: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl Service {
    fn with(status: &'static str, body: &'static str) -> Service {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
        let port = listener.local_addr().expect("an address").port();
        let origin = format!("http://127.0.0.1:{port}");
        let sent = Arc::new(Mutex::new(Vec::new()));
        let (own, body) = (Arc::clone(&sent), body.replace("{origin}", &origin));
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let mut bytes = Vec::new();
                let mut buffer = [0_u8; 65536];
                loop {
                    let read = stream.read(&mut buffer).expect("the request");
                    bytes.extend_from_slice(&buffer[..read]);
                    if read == 0 || is_whole(&bytes) {
                        break;
                    }
                }
                own.lock().expect("the requests").push(bytes);
                let size = body.len();
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n{body}"
                );
            }
        });
        Service { origin, sent }
    }

    fn good() -> Service {
        let body = r#"{"id":"3q2-7wAAAAC-ASNFZ4mrzQ","url":"{origin}/s/3q2-7wAAAAC-ASNFZ4mrzQ","created":"2026-12-29T08:15:42Z","expires":"2027-01-05T08:15:42Z"}"#;
        Service::with("201 Created", body)
    }

    fn requests(&self) -> Vec<Vec<u8>> {
        self.sent.lock().expect("the requests").clone()
    }
}

fn head_end(bytes: &[u8]) -> Option<usize> {
    bytes.windows(4).position(|four| four == b"\r\n\r\n")
}

fn is_whole(bytes: &[u8]) -> bool {
    let Some(end) = head_end(bytes) else {
        return false;
    };
    let head = String::from_utf8_lossy(&bytes[..end]).to_lowercase();
    let length = head.split("content-length: ").nth(1).expect("a length");
    let length: usize = length.lines().next().unwrap().parse().unwrap();
    bytes.len() >= end + 4 + length
}

/// The key of a link (base64url with no padding).
fn key_of(text: &str) -> Key {
    let signs = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let (mut bytes, mut bits, mut held) = (Vec::new(), 0, 0_u32);
    for sign in text.bytes() {
        let value = signs.iter().position(|own| *own == sign);
        held = (held << 6) | u32::try_from(value.expect("base64url")).unwrap();
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push(u8::try_from((held >> bits) & 255).unwrap());
        }
    }
    Key::from_bytes(bytes.try_into().expect("32 bytes"))
}

/// The example with the merge of a pull request that changes a part.
fn with_change(repo: &TestRepo) {
    repo.commit_all();
    repo.git(&["branch", "-M", "main"]);
    repo.git(&["checkout", "-q", "-b", "work"]);
    let clock = repo.read("src/clock.rs").replace("\"today\"", "\"now\"");
    repo.write("src/clock.rs", &clock);
    repo.commit_all();
    repo.git(&["checkout", "-q", "main"]);
    repo.git(&["merge", "-q", "--no-ff", "--no-verify", "-m", "m", "work"]);
}

fn comment(repo: &TestRepo, args: &[&str], service: &str) -> Ran {
    let env: [(&str, &OsString); 2] = [
        ("IKARITA_SHARE_SERVICE", &service.into()),
        ("GITHUB_BASE_REF", &"main".into()),
    ];
    let ran = repo.run_with(&[&["comment"], args].concat(), &env);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    ran
}

#[test]
fn the_link_opens_the_change_of_the_pull_request_for_7_days() {
    let repo = TestRepo::with_example("rust-request-library");
    with_change(&repo);
    let service = Service::good();
    let ran = comment(&repo, &["--link"], &service.origin);
    assert_eq!(ran.stderr, "");
    let start = format!(
        "\n\n[See this change on the map]({}/s/{ID}#k=",
        service.origin
    );
    let (before, rest) = ran.stdout.split_once(&start).expect("the link");
    assert!(before.starts_with(MARK) && before.ends_with("the changed code.**"));
    let (key, rest) = rest.split_once("&view=change). ").expect("the view");
    assert!(rest.starts_with("The link works until 5 January 2027.\n\n| Changed part |"));
    assert!(!ran.stdout.contains("ikarita open"));

    let all = service.requests();
    assert_eq!(all.len(), 1);
    let end = head_end(&all[0]).expect("a head");
    let head = String::from_utf8_lossy(&all[0][..end]).to_lowercase();
    assert!(head.contains("\r\nikarita-days: 7"), "{head}");
    assert!(!String::from_utf8_lossy(&all[0]).contains(key));
    let key = key_of(key);
    let plain = unlock(&all[0][end + 4..], &key).expect("the map");
    let map: Value = serde_json::from_slice(&plain).expect("JSON");
    // The page names the commit that a person knows, and not the merge.
    let of = |name: &str| repo.git(&["rev-parse", name]).trim().to_owned();
    assert_eq!(map["commit"]["id"], of("work"));
    assert_eq!(map["compared"]["commit"], of("HEAD^1"));
    // And the branch that gets the change, not only the number of its commit.
    let main = format!("main ({})", &of("main^1")[..7]);
    assert_eq!(map["compared"]["since"], main);
    assert_eq!(map["start"], "view=change");
}

#[test]
fn a_service_that_gives_no_link_never_stops_the_comment() {
    let repo = TestRepo::with_example("rust-request-library");
    with_change(&repo);
    let closed = "http://127.0.0.1:9".to_owned();
    let refused = r#"{"error":{"code":"too-many-requests","message":"Wait."}}"#;
    let own = [
        (
            Service::with("429 Too Many Requests", refused).origin,
            "received too many shares",
        ),
        (
            Service::with("200 OK", "<html>").origin,
            "is not an answer of an ikarita share service",
        ),
        (closed, "cannot reach the share service"),
        (
            "no address".to_owned(),
            "the address of the share service is not valid",
        ),
    ];
    let without = comment(&repo, &[], "http://127.0.0.1:9").stdout;
    assert!(without.contains(COMMAND));
    for (service, reason) in own {
        let ran = comment(&repo, &["--link"], &service);
        assert_eq!(ran.stdout, without);
        assert!(
            ran.stderr.contains("the comment has no link to the map"),
            "{}",
            ran.stderr
        );
        assert!(ran.stderr.contains(reason), "{}", ran.stderr);
    }
}

#[test]
fn a_change_of_no_part_sends_nothing() {
    let repo = TestRepo::with_example("rust-request-library");
    repo.write("NOTES.md", "# Notes\n");
    repo.commit_all();
    let service = Service::good();
    let ran = comment(&repo, &["--link"], &service.origin);
    assert_eq!(ran.stdout, "");
    assert!(service.requests().is_empty());
    let ran = repo.run(&["comment", "--service", &service.origin]);
    assert_eq!(ran.code, Some(2));
    assert!(ran.stderr.contains("--service needs --link"));
}

#[test]
fn a_second_run_changes_one_form_into_the_other() {
    let repo = library();
    let off = repo.read(FILE);
    let ran = repo.run(&["comment", "--on", "--link"]);
    let fact = "GitHub sends a locked map to ikarita.dev at each push. ikarita.dev cannot read it, because the key is only in the link.\nEach person who can read the pull request can open the map. In a public repository, this is everybody. In a private one, it is only your team.\n";
    assert!(ran.stdout.starts_with(fact), "{}{}", ran.stdout, ran.stderr);
    assert!(
        ran.stdout
            .contains("\nWrote .github/workflows/ikarita-comment.yml. ")
    );
    let on = repo.read(FILE);
    assert!(!on.contains("IKARITA_SHARE_SERVICE"));
    let ran = repo.run(&["comment", "--on", "--link"]);
    assert!(
        ran.stdout
            .contains("\nThe comment is on already, with the link to the map: ")
    );

    let own = [
        "comment",
        "--on",
        "--link",
        "--service",
        "https://maps.example:8443",
    ];
    let ran = repo.run(&own);
    assert!(
        ran.stdout
            .starts_with("GitHub sends a locked map to maps.example:8443 at")
    );
    let line = "\n          IKARITA_SHARE_SERVICE: \"https://maps.example:8443\"\n";
    assert_eq!(repo.read(FILE).replace(line, "\n"), on);
    let ran = repo.run(&["comment", "--on"]);
    assert!(ran.stdout.contains("The comment has no link to the map."));
    assert_eq!(repo.read(FILE), off);

    // The file of a person stays, in both forms.
    for text in [&off, &on] {
        let changed = text.replace("ubuntu-latest", "ubuntu-24.04");
        repo.write(FILE, &changed);
        for args in [&["comment", "--on"][..], &["comment", "--on", "--link"]] {
            assert_eq!(repo.run(args).code, Some(2));
            assert_eq!(repo.read(FILE), changed);
        }
    }
}

/// The variable `LINK` of the step that makes the text.
fn link_of(repo: &TestRepo) -> String {
    let all = YamlLoader::load_from_str(&repo.read(FILE)).expect("YAML");
    let steps = all[0]["jobs"]["read"]["steps"].as_vec().expect("the steps");
    let step = steps
        .iter()
        .find_map(|step: &Yaml| step["env"]["LINK"].as_str());
    step.expect("the variable").to_owned()
}

#[test]
fn the_job_never_prints_the_link_and_a_fork_sends_nothing() {
    let repo = library();
    repo.run(&["comment", "--on", "--link"]);
    assert_eq!(
        link_of(&repo),
        "${{ github.event.pull_request.head.repo.full_name == github.repository && 'yes' || '' }}"
    );
    with_change(&repo);
    let script = script(&repo, "read");
    assert!(!script.contains("${{"));
    let run = |name: &str, link: &str, service: &str| {
        let folder = runner(&repo, name);
        let line = format!("cd '{}'\n{script}", repo.root.display());
        let home = folder.display().to_string();
        let env = [
            ("LINK", link),
            ("IKARITA_SHARE_SERVICE", service),
            ("GITHUB_BASE_REF", "main"),
            ("HOME", &home),
        ];
        let ran = bash(&folder, &line, &env);
        assert_eq!((ran.code, &*ran.stdout, &*ran.stderr), (Some(0), "", ""));
        let read = |name: &str| fs::read_to_string(folder.join(name)).unwrap_or_default();
        assert_eq!(read("comment/state"), "text\n");
        (read("comment/text.md"), read("summary.md"))
    };
    let service = Service::good();
    let (text, summary) = run("same", "yes", &service.origin);
    assert!(text.contains("[See this change on the map](http://127.0.0.1:"));
    assert_eq!(summary, text);

    let (text, summary) = run("fork", "", &service.origin);
    assert!(text.contains(COMMAND));
    assert_eq!(summary, text);
    assert_eq!(service.requests().len(), 1);

    let (text, summary) = run("closed", "yes", "http://127.0.0.1:9");
    assert!(text.contains(COMMAND));
    let more = summary.strip_prefix(&text).expect("the text first");
    assert!(
        more.starts_with("\n    ikarita: the comment has no link to the map"),
        "{more}"
    );
}
