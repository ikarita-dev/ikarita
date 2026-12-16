//! The unit tests of the answers to a local page (14b, "A share from a
//! local page"; D193): the preflight and `Access-Control-Allow-Origin:
//! null` only on the two write routes, only for `Origin: null`, never
//! counted in a limit, and off with `LOCAL_PAGES` other than `on`.

use ikarita_share::api::header as h;

use crate::answer::Answer;
use crate::api_tests::{NOW, TOKEN, VERSION, code, post, settings, stored};
use crate::fake::{Fake, Sent, run};
use crate::route::answer;

const ORIGIN: &str = "Access-Control-Allow-Origin";

fn send_with(fake: &Fake, mut sent: Sent, on: bool) -> Answer {
    let mut settings = settings(NOW);
    settings.local_pages = on;
    run(answer(fake, &mut sent, &settings))
}

fn send(fake: &Fake, sent: Sent) -> Answer {
    send_with(fake, sent, true)
}

fn preflight(path: &str, method: &str) -> Sent {
    Sent::new("OPTIONS", path)
        .header("Origin", "null")
        .header("Access-Control-Request-Method", method)
}

fn id_path(id: &str) -> String {
    format!("/api/v1/shares/{id}")
}

#[test]
fn the_preflight_of_a_post_allows_the_headers_of_the_api() {
    let fake = Fake::new().with_view(VERSION);
    let answer = send(&fake, preflight("/api/v1/shares", "POST"));
    assert_eq!(answer.status, 204);
    assert!(answer.body.is_empty());
    assert_eq!(answer.header(ORIGIN), Some("null"));
    assert_eq!(answer.header("Access-Control-Allow-Methods"), Some("POST"));
    assert_eq!(
        answer.header("Access-Control-Allow-Headers"),
        Some(
            format!(
                "Content-Type, {}, {}, {}",
                h("Version"),
                h("Days"),
                h("Delete-Hash")
            )
            .as_str()
        )
    );
    assert_eq!(answer.header("Access-Control-Max-Age"), Some("600"));
    assert_eq!(answer.header("Vary"), Some("Origin"));
    assert_eq!(answer.header("Cache-Control"), Some("no-store"));
    assert!(answer.header("Access-Control-Allow-Credentials").is_none());
    // A preflight is not counted in a limit.
    assert!(fake.limited.borrow().is_empty());
}

#[test]
fn the_preflight_of_a_delete_allows_the_delete_token() {
    let fake = Fake::new().with_view(VERSION);
    let id = stored(&fake, "30");
    let answer = send(&fake, preflight(&id_path(&id), "DELETE"));
    assert_eq!(answer.status, 204);
    assert_eq!(answer.header(ORIGIN), Some("null"));
    assert_eq!(
        answer.header("Access-Control-Allow-Methods"),
        Some("DELETE")
    );
    assert_eq!(
        answer.header("Access-Control-Allow-Headers"),
        Some(h("Delete-Token").as_str())
    );
}

#[test]
fn a_post_and_a_delete_of_a_local_page_get_the_origin_null() {
    let fake = Fake::new().with_view(VERSION);
    let created = send(&fake, post("203.0.113.1").header("Origin", "null"));
    assert_eq!(created.status, 201);
    assert_eq!(created.header(ORIGIN), Some("null"));
    assert_eq!(created.header("Vary"), Some("Origin"));
    let id = crate::api_tests::json(&created)["id"]
        .as_str()
        .expect("an id")
        .to_owned();
    // A read never gets it: only the page of the service reads a share.
    let read = send(
        &fake,
        Sent::new("GET", &id_path(&id))
            .header("Origin", "null")
            .header("CF-Connecting-IP", "203.0.113.2"),
    );
    assert_eq!(read.status, 200);
    assert!(read.header(ORIGIN).is_none());
    let deleted = send(
        &fake,
        Sent::new("DELETE", &id_path(&id))
            .header("Origin", "null")
            .header(&h("Delete-Token"), TOKEN),
    );
    assert_eq!(deleted.status, 204);
    assert_eq!(deleted.header(ORIGIN), Some("null"));
}

#[test]
fn an_error_of_a_write_route_gets_the_origin_null_so_the_page_can_read_it() {
    let fake = Fake::new().with_view(VERSION);
    fake.limits.borrow_mut().insert("POST_LIMIT", 0);
    let refused = send(&fake, post("203.0.113.1").header("Origin", "null"));
    assert_eq!(
        (refused.status, code(&refused)),
        (429, "too-many-requests".to_owned())
    );
    assert_eq!(refused.header(ORIGIN), Some("null"));
}

#[test]
fn no_other_request_gets_an_answer_of_cors() {
    let fake = Fake::new().with_view(VERSION);
    // No `Origin: null`: the tool, `curl`, or a page of a site.
    let created = send(&fake, post("203.0.113.1"));
    assert!(created.header(ORIGIN).is_none());
    let other = send(
        &fake,
        post("203.0.113.3").header("Origin", "https://site.example"),
    );
    assert!(other.header(ORIGIN).is_none());
    for sent in [
        Sent::new("OPTIONS", "/api/v1/shares"),
        Sent::new("OPTIONS", "/api/v1/shares").header("Origin", "https://site.example"),
        preflight("/s/AAAAAAAAAAAAAAAAAAAAAA", "GET"),
        preflight("/", "GET"),
    ] {
        let answer = send(&fake, sent);
        assert_eq!(answer.status, 405, "{answer:?}");
        assert!(answer.header(ORIGIN).is_none());
    }
}

#[test]
fn local_pages_other_than_on_turns_the_answers_of_cors_off() {
    let fake = Fake::new().with_view(VERSION);
    let answer = send_with(&fake, preflight("/api/v1/shares", "POST"), false);
    assert_eq!(answer.status, 405);
    assert!(answer.header(ORIGIN).is_none());
    let created = send_with(&fake, post("203.0.113.1").header("Origin", "null"), false);
    assert_eq!(created.status, 201);
    assert!(created.header(ORIGIN).is_none());
}
