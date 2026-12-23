//! The tests of the local server (23b, "The tests"): each rule of
//! "Safety", the limits, an unknown stable name, the write by rename, and
//! the steps of the port.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use super::http::{Request, answer_bytes};
use super::routes::{Call, Site, decoded};
use super::{bind, handle};
use crate::sharing::client;

const KEY: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

/// A folder of the test with one file `lib/a.ts`.
fn folder(name: &str) -> PathBuf {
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

/// The site of a map with no part and no repository.
fn site(root: PathBuf) -> Site<'static> {
    Site {
        port: 4400,
        key: KEY.to_owned(),
        page: std::sync::Mutex::new(
            "<!doctype html>{\"descriptions\":{\"template\":null,\"custom\":null,\"proposed\":null},\"served\":true}".to_owned(),
        ),
        descriptions: std::sync::Mutex::new(crate::snapshot::Descriptions::default()),
        policy: "default-src 'none'; connect-src 'self'".to_owned(),
        view: ikarita_view::template::files("0.1.0"),
        editor: super::describe::Editor {
            root: root.clone(),
            env: Vec::new(),
        },
        map: ikarita_model::Map {
            format: ikarita_model::FORMAT,
            parts: Vec::new(),
            relations: Vec::new(),
            not_looked_for: Vec::new(),
            left_out: Vec::new(),
            not_read: Vec::new(),
        },
        remake: Box::new(|_| None),
        root,
        files: HashMap::from([("js-file:lib/a.ts".to_owned(), "lib/a.ts".to_owned())]),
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
    assert_eq!(site.answer(&request("GET", "/", &[HOST], b"")).status, 200);
    for host in [
        "evil.example:4400",
        "127.0.0.1:4401",
        "localhost:4400",
        "127.0.0.1",
    ] {
        let answer = site.answer(&request("GET", "/", &[("host", host)], b""));
        assert_eq!(answer.status, 421, "{host}");
    }
    assert_eq!(site.answer(&request("GET", "/", &[], b"")).status, 421);
    let two = [HOST, HOST];
    assert_eq!(site.answer(&request("GET", "/", &two, b"")).status, 421);
}

#[test]
fn each_call_but_the_page_needs_the_key() {
    let site = site(folder("key"));
    let page = site.answer(&request("GET", "/?template", &[HOST], b""));
    assert_eq!((page.status, page.kind), (200, "text/html; charset=utf-8"));
    assert_eq!(page.policy, "default-src 'none'; connect-src 'self'");
    for key in [None, Some("00"), Some(&KEY.replace('0', "1")[..])] {
        let mut headers = vec![HOST];
        if let Some(key) = key {
            headers.push(("x-ikarita-key", key));
        }
        for (method, path) in [
            ("GET", "/top/js-file:lib%2Fa.ts"),
            ("POST", "/template"),
            ("POST", "/description"),
            ("POST", "/commit"),
            ("POST", "/share"),
        ] {
            let answer = site.answer(&request(method, path, &headers, b"{}"));
            assert_eq!(answer.status, 403, "{method} {path} {key:?}");
        }
    }
    // The template view needs no key, but the Host (D391).
    for (path, kind) in [
        ("/template.js", "text/javascript; charset=utf-8"),
        ("/edit.js", "text/javascript; charset=utf-8"),
        ("/template.css", "text/css; charset=utf-8"),
        ("/edit.css", "text/css; charset=utf-8"),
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
        "/template.js",
        &[("host", "evil.example:4400")],
        b"",
    ));
    assert_eq!(elsewhere.status, 421);
    let answer = site.answer(&request("GET", "/other", &[HOST, WITH_KEY], b""));
    assert_eq!((answer.status, answer.body.len()), (404, 0));
}

#[test]
fn options_gives_405_with_no_header_of_cors() {
    let site = site(folder("options"));
    let answer = site.answer(&request("OPTIONS", "/template", &[HOST], b""));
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
    let body = br#"{"template":"doc"}"#;
    for origin in [
        "http://evil.example",
        "null",
        "http://127.0.0.1:4401",
        "http://localhost:4400",
    ] {
        let answer = site.answer(&request(
            "POST",
            "/template",
            &[HOST, WITH_KEY, ("origin", origin)],
            body,
        ));
        assert_eq!(answer.status, 403, "{origin}");
    }
    let ok = site.answer(&request(
        "POST",
        "/template",
        &[HOST, WITH_KEY, ("origin", "http://127.0.0.1:4400")],
        body,
    ));
    assert_eq!(ok.status, 200);
}

#[test]
fn the_top_of_a_file_comes_only_for_a_part_of_the_snapshot() {
    let root = folder("top");
    let site = site(root.clone());
    let answer = site.answer(&request(
        "GET",
        "/top/js-file:lib%2Fa.ts",
        &[HOST, WITH_KEY],
        b"",
    ));
    assert_eq!(answer.status, 200);
    let value: serde_json::Value = serde_json::from_slice(&answer.body).expect("JSON");
    assert_eq!(value["path"], "lib/a.ts");
    assert_eq!(value["import"], 2);
    assert_eq!(value["lines"][0], "\"use client\";");
    assert_eq!(
        value["lines"][2].as_str().expect("line").chars().count(),
        200
    );
    for name in [
        "js-file:lib%2Fb.ts",
        "..%2F..%2Fetc%2Fpasswd",
        "js-file:lib%2Fa.ts%00",
        "%ZZ",
    ] {
        let answer = site.answer(&request(
            "GET",
            &format!("/top/{name}"),
            &[HOST, WITH_KEY],
            b"",
        ));
        assert_eq!(answer.status, 404, "{name}");
    }
    // A file that is not text gives an empty list.
    std::fs::write(root.join("lib/a.ts"), b"\x00\x01").expect("write");
    let answer = site.answer(&request(
        "GET",
        "/top/js-file:lib%2Fa.ts",
        &[HOST, WITH_KEY],
        b"",
    ));
    let value: serde_json::Value = serde_json::from_slice(&answer.body).expect("JSON");
    assert_eq!(value["lines"], serde_json::json!([]));
    assert_eq!(decoded("a%3Ab%2Fc"), Some("a:b/c".to_owned()));
}

#[test]
fn the_template_is_written_by_rename_with_the_rules_of_the_command() {
    let root = folder("template");
    let site = site(root.clone());
    let post = |body: &[u8]| site.answer(&request("POST", "/template", &[HOST, WITH_KEY], body));
    let answer = post(br#"{"template":"plain"}"#);
    assert_eq!(
        answer.status,
        200,
        "{:?}",
        String::from_utf8_lossy(&answer.body)
    );
    assert_eq!(
        std::fs::read_to_string(root.join("ikarita.toml")).expect("file"),
        "# Settings of ikarita for this repository.\n[descriptions]\ntemplate = \"plain\"\n"
    );
    let answer = post(br#"{"template":"custom","custom":"// no place"}"#);
    assert_eq!(answer.status, 400);
    let value: serde_json::Value = serde_json::from_slice(&answer.body).expect("JSON");
    assert_eq!(value["error"]["code"], "settings-bad");
    assert_eq!(post(br#"{"template":"jsdoc"}"#).status, 400);
    assert_eq!(post(b"not json").status, 400);
    let answer = post(br#"{"template":"custom","custom":"// Team: web <x>\n// {description}"}"#);
    assert_eq!(answer.status, 200);
    // The page holds the saved template now, each `<` as in a data block.
    let page = site.answer(&request("GET", "/", &[HOST], b""));
    let text = String::from_utf8(page.body).expect("text");
    assert!(text.contains(r#""descriptions":{"template":"custom","custom":"// Team: web \u003cx>\n// {description}","proposed":null},"served":true"#), "{text}");
    let names: Vec<String> = std::fs::read_dir(&root)
        .expect("list")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".tmp"))
        .collect();
    assert!(names.is_empty(), "{names:?}");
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

#[test]
fn a_slow_request_is_closed_and_a_real_one_is_answered() {
    let (listener, port) = bind(4500..=4500).expect("bind");
    let mut site = site(folder("socket"));
    site.port = port;
    let site = Arc::new(site);
    let served = Arc::clone(&site);
    let thread = std::thread::spawn(move || {
        for _ in 0..2 {
            let (stream, _) = listener.accept().expect("accept");
            handle(stream, &served);
        }
    });
    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).expect("connect");
    write!(stream, "GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n").expect("write");
    let mut text = String::new();
    stream.read_to_string(&mut text).expect("read");
    assert!(text.starts_with("HTTP/1.1 200 OK\r\n"), "{text}");
    assert!(text.contains("\r\n\r\n<!doctype html>"));
    // A head that never ends: the server closes it after its time.
    let mut slow = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).expect("connect");
    slow.set_read_timeout(Some(Duration::from_secs(20)))
        .expect("time");
    write!(slow, "GET / HTTP/1.1\r\n").expect("write");
    let start = std::time::Instant::now();
    let mut rest = Vec::new();
    let _ = slow.read_to_end(&mut rest);
    assert!(rest.is_empty());
    assert!(start.elapsed() < Duration::from_secs(15));
    thread.join().expect("the server");
}

/// The lines that tell the person to stop with Ctrl+C come only when the
/// state is serving: a signal right after them stops the tool with exit
/// code 0 (23b), not `128 + n`.
#[test]
fn the_state_is_serving_before_the_lines() {
    let mut seen = None;
    super::start(|| seen = Some(super::serving()));
    assert_eq!(seen, Some(true));
}
