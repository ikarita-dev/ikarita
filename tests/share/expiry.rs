//! Expiry against the local runtime (14b, "Tests", 2): a share of 1 day,
//! made at the offset 0, read by the service started again with the offset
//! 86400; the page `stopped`; the scheduled handler.

use super::api::{TOKEN, store};
use super::http::Request;
use super::service::{Service, VERSION, new_state};

fn id(share: &serde_json::Value) -> String {
    share["id"].as_str().expect("an id").to_owned()
}

#[test]
fn a_share_stops_at_its_time_and_is_deleted() {
    let state = new_state();
    let (read, page, swept, kept, deleted) = {
        let service = Service::with(&state, 0, None);
        (
            store(&service, VERSION, "1"),
            store(&service, VERSION, "1"),
            store(&service, VERSION, "1"),
            store(&service, VERSION, "2"),
            store(&service, VERSION, "1"),
        )
    };
    let later = Service::with(&state, 86_400, None);
    let port = later.port;

    // The API: 410 with `expires`, then the object is deleted.
    let stopped = Request::new("GET", &format!("/api/v1/shares/{}", id(&read))).send(port);
    assert_eq!(
        (stopped.status, stopped.code()),
        (410, "stopped".to_owned())
    );
    assert_eq!(stopped.json()["error"]["expires"], read["expires"]);
    let gone = Request::new("GET", &format!("/api/v1/shares/{}", id(&read))).send(port);
    assert_eq!(gone.status, 404);

    // The page: stopped.html with the date of `expires`.
    let date = &page["expires"].as_str().expect("expires")[..10];
    let shown = Request::new("GET", &format!("/s/{}", id(&page))).send(port);
    assert_eq!(shown.status, 410);
    let source =
        std::fs::read_to_string(Service::assets().join("site/stopped.html")).expect("the page");
    assert_eq!(shown.text(), source.replace("{{DATE}}", date));
    assert!(
        shown
            .text()
            .contains(&format!("This shared link stopped on {date} UTC."))
    );
    assert_eq!(shown.header("Cache-Control"), Some("no-store"));

    // DELETE of an expired share: 410, and it is deleted.
    let removed = Request::new("DELETE", &format!("/api/v1/shares/{}", id(&deleted)))
        .header("Ikarita-Delete-Token", TOKEN)
        .send(port);
    assert_eq!(
        (removed.status, removed.code()),
        (410, "stopped".to_owned())
    );

    // The scheduled handler deletes each expired object and no other: an
    // object that it deleted answers 404, not 410.
    let run = Request::new("GET", "/cdn-cgi/local/scheduled").send(port);
    assert_eq!(run.status, 200, "{}", run.text());
    let after = Request::new("GET", &format!("/api/v1/shares/{}", id(&swept))).send(port);
    assert_eq!((after.status, after.code()), (404, "not-found".to_owned()));
    let still = Request::new("GET", &format!("/api/v1/shares/{}", id(&kept))).send(port);
    assert_eq!(still.status, 200);
}
