//! The unit tests of the API (14b, "Tests", 1, 3 and 4) with the stand-in
//! of the runtime.

use ikarita_share::api::{NAME, header as h};

use crate::answer::Answer;
use crate::fake::{Fake, Sent, run};
use crate::platform::{Limit, Settings};
use crate::route::answer;
use crate::sender::delete_hash;

pub const NOW: i64 = 1_797_149_742; // 2026-12-13T08:15:42Z
pub const VERSION: &str = "0.1.0";
pub const TOKEN: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";

pub fn settings(now: i64) -> Settings {
    Settings {
        now: Some(now),
        report_address: "report@share.example".to_owned(),
        local_pages: true,
    }
}

/// Locked bytes of `n` bytes: the magic, then zeros.
pub fn locked(n: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; n];
    bytes[..4].copy_from_slice(b"IKS1");
    bytes
}

/// A valid `POST` from an address.
pub fn post(address: &str) -> Sent {
    Sent::new("POST", "/api/v1/shares")
        .header("CF-Connecting-IP", address)
        .header(&h("Version"), VERSION)
        .header(&h("Days"), "30")
        .header(&h("Delete-Hash"), &delete_hash(TOKEN))
        .body(locked(49))
}

pub fn send(fake: &Fake, mut sent: Sent, now: i64) -> Answer {
    run(answer(fake, &mut sent, &settings(now)))
}

pub fn json(answer: &Answer) -> serde_json::Value {
    serde_json::from_slice(&answer.body).expect("a JSON body")
}

/// The code of a JSON error.
pub fn code(answer: &Answer) -> String {
    json(answer)["error"]["code"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

/// Stores one share and gives its identifier.
pub fn stored(fake: &Fake, days: &str) -> String {
    let mut sent = post("203.0.113.1");
    for (name, value) in &mut sent.headers {
        if *name == h("Days") {
            days.clone_into(value);
        }
    }
    let created = send(fake, sent, NOW);
    assert_eq!(
        created.status,
        201,
        "{}",
        String::from_utf8_lossy(&created.body)
    );
    json(&created)["id"].as_str().expect("an id").to_owned()
}

#[test]
fn a_post_stores_the_locked_bytes_and_answers_201() {
    let fake = Fake::new().with_view(VERSION);
    let created = send(&fake, post("203.0.113.1"), NOW);
    assert_eq!(created.status, 201);
    assert_eq!(created.header("Cache-Control"), Some("no-store"));
    assert_eq!(created.header("Content-Type"), Some("application/json"));
    let id = "AAAAAAAAAAAAAAAAAAAAAA";
    assert_eq!(
        String::from_utf8_lossy(&created.body),
        format!(
            r#"{{"id":"{id}","url":"https://share.example/s/{id}","created":"2026-12-13T08:15:42Z","expires":"2027-01-12T08:15:42Z","bytes":49}}"#
        )
    );
    let objects = fake.objects.borrow();
    let (meta, body) = &objects[&format!("shares/{id}")];
    assert_eq!(body, &locked(49));
    let keys: Vec<&str> = meta.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        ["created", "deleteHash", "expires", "layout", "version"]
    );
    assert_eq!(meta["layout"], "1");
    assert_eq!(meta["deleteHash"], delete_hash(TOKEN));
    assert!(
        fake.log.borrow().is_empty(),
        "no log line for a success (14f)"
    );
}

#[test]
fn each_check_of_a_post_gives_its_error_in_order() {
    let fake = Fake::new().with_view(VERSION);
    let with = |name: &str, value: Option<&str>| {
        let mut sent = post("203.0.113.2");
        sent.headers.retain(|(key, _)| key != name);
        if let Some(value) = value {
            sent = sent.header(name, value);
        }
        sent
    };
    let cases: Vec<(Sent, u16, &str)> = vec![
        (with(&h("Version"), None), 400, "bad-version"),
        (with(&h("Version"), Some(".1")), 400, "bad-version"),
        (with(&h("Version"), Some("9.9.9")), 422, "version-unknown"),
        (with(&h("Days"), Some("0")), 400, "bad-days"),
        (with(&h("Days"), Some("91")), 400, "bad-days"),
        (with(&h("Days"), None), 400, "bad-days"),
        (with(&h("Delete-Hash"), Some("ABC")), 400, "bad-delete-hash"),
        (with("Content-Length", None), 411, "length-required"),
        (with("Content-Length", Some("2097153")), 413, "too-large"),
        (with("Content-Length", Some("50")), 400, "not-locked-data"),
        (post("203.0.113.2").body(locked(31)), 400, "not-locked-data"),
        (
            post("203.0.113.2").body(b"IKS2".repeat(10)),
            400,
            "not-locked-data",
        ),
    ];
    for (sent, status, expected) in cases {
        fake.limited.borrow_mut().clear();
        let answer = send(&fake, sent, NOW);
        assert_eq!(
            (answer.status, code(&answer)),
            (status, expected.to_owned())
        );
        assert_eq!(answer.header("Cache-Control"), Some("no-store"));
    }
    let unknown = send(&fake, with(&h("Version"), Some("9.9.9")), NOW);
    assert_eq!(
        json(&unknown)["error"]["message"],
        format!("This service has no view for {NAME} 9.9.9.")
    );
    let large = send(&fake, with("Content-Length", Some("2097153")), NOW);
    assert_eq!(
        String::from_utf8_lossy(&large.body),
        r#"{"error":{"code":"too-large","message":"The locked map is larger than 2097152 bytes (2 MiB)."}}"#
    );
    assert!(fake.objects.borrow().is_empty());
}

#[test]
fn the_sixth_post_in_one_minute_from_one_sender_is_refused() {
    let fake = Fake::new().with_view(VERSION);
    fake.limits.borrow_mut().insert("POST_LIMIT", 5);
    fake.limits.borrow_mut().insert("ALL_POSTS", 300);
    for _ in 0..5 {
        assert_eq!(send(&fake, post("203.0.113.3"), NOW).status, 201);
    }
    let sixth = send(&fake, post("203.0.113.3"), NOW);
    assert_eq!(
        (sixth.status, code(&sixth)),
        (429, "too-many-requests".to_owned())
    );
    assert_eq!(sixth.header("Retry-After"), Some("60"));
    // Another sender is not limited by the first.
    assert_eq!(send(&fake, post("203.0.113.4"), NOW).status, 201);
    let limited = fake.limited.borrow();
    assert_eq!(limited[0], (Limit::Post, "post:203.0.113.3".to_owned()));
    assert_eq!(limited[1], (Limit::AllPosts, "all".to_owned()));
    let ipv6 = Fake::new().with_view(VERSION);
    send(&ipv6, post("2001:db8:1:2:3:4:5:6"), NOW);
    assert_eq!(ipv6.limited.borrow()[0].1, "post:2001:db8:1:2::/64");
}

#[test]
fn all_posts_limits_each_sender_together() {
    let fake = Fake::new().with_view(VERSION);
    fake.limits.borrow_mut().insert("ALL_POSTS", 2);
    assert_eq!(send(&fake, post("203.0.113.5"), NOW).status, 201);
    assert_eq!(send(&fake, post("203.0.113.6"), NOW).status, 201);
    assert_eq!(send(&fake, post("203.0.113.7"), NOW).status, 429);
}

#[test]
fn the_reads_and_the_deletes_have_their_keys() {
    let fake = Fake::new().with_view(VERSION);
    let id = stored(&fake, "30");
    fake.limited.borrow_mut().clear();
    send(
        &fake,
        Sent::new("GET", &format!("/api/v1/shares/{id}"))
            .header("CF-Connecting-IP", "198.51.100.1"),
        NOW,
    );
    send(
        &fake,
        Sent::new("GET", &format!("/s/{id}")).header("CF-Connecting-IP", "198.51.100.1"),
        NOW,
    );
    send(
        &fake,
        Sent::new("DELETE", &format!("/api/v1/shares/{id}")),
        NOW,
    );
    let limited = fake.limited.borrow();
    assert_eq!(limited[0], (Limit::Read, "read:198.51.100.1".to_owned()));
    assert_eq!(limited[1], (Limit::Read, "read:198.51.100.1".to_owned()));
    assert_eq!(limited[2], (Limit::Post, "post:unknown".to_owned()));
}

#[test]
fn two_shares_of_the_same_bytes_are_two_objects() {
    let fake = Fake::new().with_view(VERSION);
    let a = stored(&fake, "30");
    let b = stored(&fake, "30");
    assert_ne!(a, b);
    assert_eq!(fake.objects.borrow().len(), 2);
}

#[test]
fn a_get_gives_the_bytes_and_the_headers_of_the_share() {
    let fake = Fake::new().with_view(VERSION);
    let id = stored(&fake, "1");
    let got = send(
        &fake,
        Sent::new("GET", &format!("/api/v1/shares/{id}")),
        NOW,
    );
    assert_eq!(got.status, 200);
    assert_eq!(got.body, locked(49));
    assert_eq!(got.header("Content-Type"), Some("application/octet-stream"));
    assert_eq!(got.header(&h("Created")), Some("2026-12-13T08:15:42Z"));
    assert_eq!(got.header(&h("Expires")), Some("2026-12-14T08:15:42Z"));
    assert_eq!(got.header(&h("Version")), Some(VERSION));
    // At the time of `expires`, the share stops and is deleted.
    let late = send(
        &fake,
        Sent::new("GET", &format!("/api/v1/shares/{id}")),
        NOW + 86_400,
    );
    assert_eq!(
        String::from_utf8_lossy(&late.body),
        r#"{"error":{"code":"stopped","message":"This shared link stopped on 2026-12-14 UTC.","expires":"2026-12-14T08:15:42Z"}}"#
    );
    assert_eq!(late.status, 410);
    assert!(fake.objects.borrow().is_empty());
    let gone = send(
        &fake,
        Sent::new("GET", &format!("/api/v1/shares/{id}")),
        NOW,
    );
    assert_eq!((gone.status, code(&gone)), (404, "not-found".to_owned()));
    let bad = send(&fake, Sent::new("GET", "/api/v1/shares/short"), NOW);
    assert_eq!((bad.status, code(&bad)), (400, "bad-id".to_owned()));
}

#[test]
fn a_delete_needs_the_token_of_the_share() {
    let fake = Fake::new().with_view(VERSION);
    let id = stored(&fake, "30");
    let path = format!("/api/v1/shares/{id}");
    let delete = |token: Option<&str>, now: i64| {
        let mut sent = Sent::new("DELETE", &path);
        if let Some(token) = token {
            sent = sent.header(&h("Delete-Token"), token);
        }
        send(&fake, sent, now)
    };
    let none = delete(None, NOW);
    assert_eq!(
        (none.status, code(&none)),
        (400, "bad-delete-token".to_owned())
    );
    let wrong = delete(Some("BAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8"), NOW);
    assert_eq!(
        (wrong.status, code(&wrong)),
        (403, "wrong-delete-token".to_owned())
    );
    let done = delete(Some(TOKEN), NOW);
    assert_eq!(done.status, 204);
    assert!(done.body.is_empty());
    let again = delete(Some(TOKEN), NOW);
    assert_eq!((again.status, code(&again)), (404, "not-found".to_owned()));
    let late_id = stored(&fake, "1");
    let late = send(
        &fake,
        Sent::new("DELETE", &format!("/api/v1/shares/{late_id}")).header(&h("Delete-Token"), TOKEN),
        NOW + 86_400,
    );
    assert_eq!((late.status, code(&late)), (410, "stopped".to_owned()));
    assert!(fake.objects.borrow().is_empty());
}
