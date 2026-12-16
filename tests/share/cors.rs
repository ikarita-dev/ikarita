//! The answers to a local page against the local runtime (14b, "A share
//! from a local page", "Tests"; D193): the preflight and
//! `Access-Control-Allow-Origin: null` on the two write routes only, a
//! preflight that the limit of the sender does not count, and
//! `LOCAL_PAGES` that turns them off.

use super::api::{TOKEN, locked, new_sender, post};
use super::http::{Answer, Request};
use super::service::{Service, VERSION, new_state};

const ORIGIN: &str = "Access-Control-Allow-Origin";

fn preflight(path: &str, method: &str, sender: &str) -> Request {
    Request::new("OPTIONS", path)
        .header("CF-Connecting-IP", sender)
        .header("Origin", "null")
        .header("Access-Control-Request-Method", method)
}

fn assert_preflight(answer: &Answer, method: &str, headers: &str) {
    assert_eq!(answer.status, 204, "{}", answer.text());
    assert_eq!(answer.all(ORIGIN), ["null"]);
    assert_eq!(answer.all("Access-Control-Allow-Methods"), [method]);
    assert_eq!(answer.all("Access-Control-Allow-Headers"), [headers]);
    assert_eq!(answer.all("Access-Control-Max-Age"), ["600"]);
    assert_eq!(answer.all("Vary"), ["Origin"]);
    assert!(answer.header("Access-Control-Allow-Credentials").is_none());
}

#[test]
fn a_local_page_can_post_and_delete_and_nothing_else() {
    let service = Service::start();
    let port = service.port;
    let sender = new_sender();
    // Ten preflights, then the five posts of the limit of one sender: a
    // preflight is not counted.
    for _ in 0..10 {
        let answer = preflight("/api/v1/shares", "POST", &sender).send(port);
        assert_preflight(
            &answer,
            "POST",
            "Content-Type, Ikarita-Version, Ikarita-Days, Ikarita-Delete-Hash",
        );
    }
    let mut ids = Vec::new();
    for _ in 0..5 {
        let mut request = post(VERSION, "30").header("Origin", "null");
        for (name, value) in &mut request.headers {
            if name == "CF-Connecting-IP" {
                value.clone_from(&sender);
            }
        }
        let answer = request.body(locked(49)).send(port);
        assert_eq!(answer.status, 201, "{}", answer.text());
        assert_eq!(answer.all(ORIGIN), ["null"]);
        ids.push(answer.json()["id"].as_str().expect("an id").to_owned());
    }
    // A read never gets the header, also with `Origin: null`.
    let read = Request::new("GET", &format!("/api/v1/shares/{}", ids[0]))
        .header("CF-Connecting-IP", &new_sender())
        .header("Origin", "null")
        .send(port);
    assert_eq!(read.status, 200);
    assert!(read.header(ORIGIN).is_none());
    let page = Request::new("OPTIONS", &format!("/s/{}", ids[0]))
        .header("Origin", "null")
        .send(port);
    assert_eq!(page.status, 405);
    assert!(page.header(ORIGIN).is_none());
    // The delete: its preflight, then the delete with the token.
    let path = format!("/api/v1/shares/{}", ids[0]);
    let answer = preflight(&path, "DELETE", &new_sender()).send(port);
    assert_preflight(&answer, "DELETE", "Ikarita-Delete-Token");
    let deleted = Request::new("DELETE", &path)
        .header("CF-Connecting-IP", &new_sender())
        .header("Origin", "null")
        .header("Ikarita-Delete-Token", TOKEN)
        .send(port);
    assert_eq!(deleted.status, 204, "{}", deleted.text());
    assert_eq!(deleted.all(ORIGIN), ["null"]);
    // No `Origin: null`: no answer of CORS.
    let plain = post(VERSION, "30").body(locked(49)).send(port);
    assert_eq!(plain.status, 201);
    assert!(plain.header(ORIGIN).is_none());
    let other = Request::new("OPTIONS", "/api/v1/shares")
        .header("Origin", "https://site.example")
        .send(port);
    assert_eq!(other.status, 405);
    assert!(other.header(ORIGIN).is_none());
}

#[test]
fn local_pages_off_turns_the_answers_of_cors_off() {
    let state = new_state();
    let service = Service::with_vars(&state, 0, &[("LOCAL_PAGES", "off")]);
    let answer = preflight("/api/v1/shares", "POST", &new_sender()).send(service.port);
    assert_eq!(answer.status, 405, "{}", answer.text());
    assert!(answer.header(ORIGIN).is_none());
    let created = post(VERSION, "30")
        .header("Origin", "null")
        .body(locked(49))
        .send(service.port);
    assert_eq!(created.status, 201, "{}", created.text());
    assert!(created.header(ORIGIN).is_none());
}
