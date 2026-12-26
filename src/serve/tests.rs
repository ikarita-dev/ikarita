//! The tests of the local server (23b, "The tests"): each rule of
//! "Safety", the limits, an unknown stable name, the write by rename, and
//! the steps of the port.

use std::io::{Read, Write};
use std::path::PathBuf;

use super::http::{Request, answer_bytes};
use super::routes::{Call, Site};
use crate::sharing::client;

const KEY: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

/// A folder of the test with one file `lib/a.ts`.
pub(super) fn folder(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("ikarita-serve-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("lib")).expect("folder");
    std::fs::write(
        root.join("lib/a.ts"),
        format!(
            "\"use client\";\nimport {{ b }} from \"./b\";\n{}\n",
            "x".repeat(300)
        ),
    )
    .expect("file");
    root
}

#[test]
fn only_a_known_change_has_a_difference() {
    let site = site(folder("differs"));
    let ask = |path: &str| site.answer(&request("GET", path, &[HOST, WITH_KEY], b""));
    let answer = ask("/differs/now");
    assert_eq!((answer.status, answer.kind), (200, "application/json"));
    for path in ["/differs", "/differs/", "/differs/HEAD", "/differs/../a"] {
        assert_eq!(ask(path).status, 404, "{path}");
    }
}

/// The site of a map with no part and no repository.
pub(super) fn site(root: PathBuf) -> Site<'static> {
    Site {
        port: 4400,
        key: KEY.to_owned(),
        door: super::door::Door::new().expect("random bytes"),
        page: std::sync::Mutex::new("<!doctype html>{\"served\":true}".to_owned()),
        policy: "default-src 'none'; connect-src 'self'".to_owned(),
        view: ikarita_view::served::files("0.1.0"),
        reader: super::read::Reader::new(root.clone(), &["lib/a.ts".to_owned()]),
        editor: super::describe::Editor::new(root, Vec::new()),
        map: ikarita_model::Map {
            format: ikarita_model::FORMAT,
            parts: Vec::new(),
            relations: Vec::new(),
            not_looked_for: Vec::new(),
            left_out: Vec::new(),
            not_read: Vec::new(),
        },
        remake: Box::new(|_| None),
        reasons: Box::new(|| serde_json::json!({ "commits": [] })),
        tables: serde_json::json!([]),
        signs: super::signs::Signs::default(),
        stops: false,
        differs: Box::new(|commit| {
            (commit == "now").then(|| serde_json::json!({ "follows": true }))
        }),
        ages: Box::new(|part| serde_json::json!({ "part": part })),
        files: std::sync::Mutex::default(),
        forward: Box::new(|call| {
            Ok(client::Answer {
                status: 201,
                retry_after: None,
                body: match call {
                    Call::Post { days, hash, locked } => {
                        format!(
                            "{{\"days\":{days},\"hash\":\"{hash}\",\"bytes\":{}}}",
                            locked.len()
                        )
                    }
                    Call::Delete { id, token } => {
                        format!("{{\"id\":\"{id}\",\"token\":\"{token}\"}}")
                    }
                }
                .into_bytes(),
            })
        }),
    }
}

fn request(method: &str, path: &str, headers: &[(&str, &str)], body: &[u8]) -> Request {
    Request {
        method: method.to_owned(),
        path: path.to_owned(),
        headers: headers
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect(),
        body: body.to_vec(),
    }
}

const HOST: (&str, &str) = ("host", "127.0.0.1:4400");
const WITH_KEY: (&str, &str) = ("x-ikarita-key", KEY);

#[test]
fn the_host_must_be_the_address_of_the_server() {
    let site = site(folder("host"));
    let page = site.door.path();
    assert_eq!(
        site.answer(&request("GET", &page, &[HOST], b"")).status,
        200
    );
    for host in [
        "evil.example:4400",
        "127.0.0.1:4401",
        "localhost:4400",
        "127.0.0.1",
    ] {
        let answer = site.answer(&request("GET", &page, &[("host", host)], b""));
        assert_eq!(answer.status, 421, "{host}");
    }
    assert_eq!(site.answer(&request("GET", &page, &[], b"")).status, 421);
    let two = [HOST, HOST];
    assert_eq!(site.answer(&request("GET", &page, &two, b"")).status, 421);
}

#[test]
fn each_call_but_the_page_needs_the_key() {
    let site = site(folder("key"));
    let page = site.answer(&request("GET", &(site.door.path() + "?x"), &[HOST], b""));
    assert_eq!((page.status, page.kind), (200, "text/html; charset=utf-8"));
    assert_eq!(page.policy, "default-src 'none'; connect-src 'self'");
    for key in [None, Some("00"), Some(&KEY.replace('0', "1")[..])] {
        let mut headers = vec![HOST];
        if let Some(key) = key {
            headers.push(("x-ikarita-key", key));
        }
        for (method, path) in [
            ("POST", "/description"),
            ("POST", "/commit"),
            ("POST", "/share"),
            ("POST", "/read"),
            ("GET", "/differs/now"),
            ("GET", "/tables"),
            ("GET", "/ages"),
            ("GET", "/age/js-app:."),
        ] {
            let answer = site.answer(&request(method, path, &headers, b"{}"));
            assert_eq!(answer.status, 403, "{method} {path} {key:?}");
        }
    }
    // The files of the edit need no key, but the Host (D391, D526).
    for (path, kind) in [
        ("/edit.js", "text/javascript; charset=utf-8"),
        ("/edit.css", "text/css; charset=utf-8"),
        ("/read.js", "text/javascript; charset=utf-8"),
        ("/read.css", "text/css; charset=utf-8"),
    ] {
        let file = site.answer(&request("GET", path, &[HOST], b""));
        assert_eq!((file.status, file.kind), (200, kind));
        assert!(!file.body.is_empty());
        assert_eq!(
            site.answer(&request("POST", path, &[HOST], b"")).status,
            403
        );
    }
    let elsewhere = site.answer(&request(
        "GET",
        "/edit.js",
        &[("host", "evil.example:4400")],
        b"",
    ));
    assert_eq!(elsewhere.status, 421);
    // The routes of the old choice are gone (D590).
    for (method, path) in [("GET", "/other"), ("GET", "/top/x"), ("POST", "/template")] {
        let answer = site.answer(&request(method, path, &[HOST, WITH_KEY], b""));
        assert_eq!((answer.status, answer.body.len()), (404, 0), "{path}");
    }
}

#[test]
fn options_gives_405_with_no_header_of_cors() {
    let site = site(folder("options"));
    let answer = site.answer(&request("OPTIONS", "/description", &[HOST], b""));
    assert_eq!(answer.status, 405);
    let bytes = String::from_utf8(answer_bytes(&answer)).expect("text");
    assert!(!bytes.contains("Access-Control"), "{bytes}");
    assert!(bytes.contains("X-Content-Type-Options: nosniff\r\n"));
    assert!(bytes.contains("Referrer-Policy: no-referrer\r\n"));
    assert!(bytes.contains("Connection: close\r\n"));
}

#[test]
fn a_post_from_another_origin_is_refused() {
    let site = site(folder("origin"));
    let post = |origin: &str| {
        let headers = [
            HOST,
            WITH_KEY,
            ("origin", origin),
            ("ikarita-days", "30"),
            ("ikarita-delete-hash", "ab"),
        ];
        site.answer(&request("POST", "/share", &headers, b"x"))
            .status
    };
    for origin in [
        "http://evil.example",
        "null",
        "http://127.0.0.1:4401",
        "http://localhost:4400",
    ] {
        assert_eq!(post(origin), 403, "{origin}");
    }
    assert_eq!(post("http://127.0.0.1:4400"), 201);
}

/// The text of a file has the rules of each other call (34a), and no
/// browser keeps it.
#[test]
fn read_needs_the_host_the_key_and_the_origin_and_is_never_kept() {
    let site = site(folder("read"));
    let body = br#"{"file":"lib/a.ts"}"#;
    let read = |headers: &[(&str, &str)]| site.answer(&request("POST", "/read", headers, body));
    let good = read(&[HOST, WITH_KEY, ("origin", "http://127.0.0.1:4400")]);
    assert_eq!((good.status, good.kind), (200, "application/json"));
    let bytes = String::from_utf8(answer_bytes(&good)).expect("text");
    assert!(bytes.contains("\r\nCache-Control: no-store\r\n"));
    assert!(bytes.contains("\r\nX-Content-Type-Options: nosniff\r\n"));
    assert!(bytes.contains("use client"));
    assert_eq!(read(&[HOST]).status, 403);
    assert_eq!(read(&[("host", "evil.example"), WITH_KEY]).status, 421);
    for origin in ["null", "http://evil.example", "http://127.0.0.1:4401"] {
        let answer = read(&[HOST, WITH_KEY, ("origin", origin)]);
        assert_eq!((answer.status, answer.body.len()), (403, 0), "{origin}");
    }
    // Only `POST /read` reads, and no path is in an address.
    for path in [
        "/read",
        "/read/lib/a.ts",
        "/lib/a.ts",
        "/read?file=lib/a.ts",
    ] {
        let answer = site.answer(&request("GET", path, &[HOST, WITH_KEY], b""));
        assert_eq!((answer.status, answer.body.len()), (404, 0), "{path}");
    }
}

#[test]
fn share_goes_through_the_server() {
    let site = site(folder("share"));
    let answer = site.answer(&request(
        "POST",
        "/share",
        &[
            HOST,
            WITH_KEY,
            ("ikarita-days", "30"),
            ("ikarita-delete-hash", "ab"),
        ],
        b"locked",
    ));
    assert_eq!(answer.status, 201);
    assert_eq!(answer.body, br#"{"days":30,"hash":"ab","bytes":6}"#);
    let id = "AAAAAAAAAAAAAAAAAAAAAA";
    let answer = site.answer(&request(
        "DELETE",
        &format!("/share/{id}"),
        &[HOST, WITH_KEY, ("ikarita-delete-token", "t")],
        b"",
    ));
    assert_eq!(
        answer.body,
        format!("{{\"id\":\"{id}\",\"token\":\"t\"}}").into_bytes()
    );
    let missing = site.answer(&request("POST", "/share", &[HOST, WITH_KEY], b"x"));
    assert_eq!(missing.status, 400);
}

/// 29c, "Save": each load of the page asks if git ignores a description
/// file. The opening of the repository there made a person wait up to half
/// a second for the page, because it lists each file.
#[cfg(unix)]
#[test]
fn a_load_of_the_page_makes_one_call_of_git() {
    use std::os::unix::fs::PermissionsExt;

    let root = folder("one-call");
    let bin = root.join("bin");
    let calls = root.join("calls.txt");
    std::fs::create_dir(&bin).expect("folder");
    // Exit code 1 of `git check-ignore`: git ignores no path of the list.
    std::fs::write(
        bin.join("git"),
        format!("#!/bin/sh\necho \"$*\" >> '{}'\nexit 1\n", calls.display()),
    )
    .expect("the fake git");
    std::fs::set_permissions(bin.join("git"), std::fs::Permissions::from_mode(0o755))
        .expect("executable");
    let map = include_str!("../../testdata/examples/ruby-rails-esbuild/expected/map.json");
    let map = ikarita_model::Map::from_json(map).expect("a map");
    let env = vec![("PATH".into(), bin.into_os_string())];
    let files = super::describe::Editor::new(root.clone(), env)
        .files(&map)
        .expect("the description files");
    assert!(!files.is_empty());
    let calls = std::fs::read_to_string(calls).expect("the calls");
    assert_eq!(calls.lines().count(), 1, "{calls}");
    assert!(calls.contains("check-ignore"), "{calls}");
    let _ = std::fs::remove_dir_all(&root);
}

/// Ends `accept` also when the test fails: else the scope of its threads
/// waits for ever, and the message of the failure never comes.
struct Closes<'a>(u16, &'a std::sync::atomic::AtomicBool);

impl Drop for Closes<'_> {
    fn drop(&mut self) {
        super::close(self.0, self.1);
    }
}

/// A browser opens connections that it does not use. Before, each one held
/// the old server for a second, and the new one could lose its port.
#[test]
fn a_connection_with_no_request_does_not_hold_a_server_that_ends() {
    let (listener, port) = super::bind(0..=0).expect("a port");
    let site = site(folder("idle"));
    let closed = std::sync::atomic::AtomicBool::new(false);
    let minute = std::time::Duration::from_secs(60);
    std::thread::scope(|scope| {
        let _closes = Closes(port, &closed);
        scope.spawn(|| super::accept(&listener, &site, &closed));
        let place = (std::net::Ipv4Addr::LOCALHOST, port);
        let _idle = std::net::TcpStream::connect(place).expect("it listens");
        // The answer to a later connection: the server knows the first one.
        let mut next = std::net::TcpStream::connect(place).expect("it listens");
        next.set_read_timeout(Some(minute)).expect("a limit");
        next.write_all(b"GET / HTTP/1.1\r\n\r\n")
            .expect("a request");
        next.read_to_end(&mut Vec::new()).expect("an answer");
        site.signs.end();
        assert!(
            site.signs.wait_for_end(minute),
            "an open connection holds it"
        );
    });
}
