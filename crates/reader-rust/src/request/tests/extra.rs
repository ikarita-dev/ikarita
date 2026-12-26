//! The route calls of axum-extra, and the ones that the reader does not know (33d, "The routes").

use super::{facts_of, routes};

const OTHER: &str = "! Axum routes of a call that the map does not know, for example .typed_get";

fn find(text: &str) -> Vec<String> {
    routes(&[("src/lib.rs", text)])
}

#[test]
fn a_route_with_a_redirect_for_the_last_slash_is_a_route() {
    let text = r#"
fn r(metrics: &Metrics) -> Router {
    Router::new()
        .route("/health", get(h))
        .route_with_tsr("/about", internal(metrics, about))
        .route_with_tsr("/users/{id}/", get(show).post(edit))
        .nest("/admin", Router::new().route_with_tsr("/logs", get(h)))
}
fn internal<H>(metrics: &Metrics, handler: H) -> MethodRouter { get(handler).layer(l) }
async fn about() {}
"#;
    assert_eq!(
        find(text),
        [
            "GET /about src/lib.rs:5",
            "GET /admin/logs src/lib.rs:7",
            "GET /health src/lib.rs:4",
            "GET /users/{id}/ src/lib.rs:6",
            "POST /users/{id}/ src/lib.rs:6",
        ]
    );
}

#[test]
fn a_path_in_vpath_is_a_text() {
    let text = r#"
fn r() -> Router {
    Router::new()
        .route(vpath!("/a"), get(h))
        .route_with_tsr(axum_extra::vpath!("/b/{id}"), get(h))
}
"#;
    assert_eq!(
        find(text),
        ["GET /a src/lib.rs:4", "GET /b/{id} src/lib.rs:5"]
    );
}

#[test]
fn a_route_call_that_the_reader_does_not_know_has_an_entry() {
    let text = r#"
fn r() -> Router {
    let users = Resource::named("users").index(list).show(show);
    Router::new()
        .route("/a", get(h))
        .typed_get(users_show)
        .typed_delete(users_destroy)
        .route_service_with_tsr("/files", service)
        .page("/b", get(h))
        .layer(l)
        .with_state(s)
        .merge(users)
        .route("/c", get(h))
}
fn client(client: &Client) { client.send("/x", body()); map.get("/y"); }
"#;
    let lines = [3, 6, 7, 8, 9].map(|line| format!("{OTHER} src/lib.rs:{line}"));
    let known = ["GET /a src/lib.rs:5", "GET /c src/lib.rs:13"].map(str::to_owned);
    assert_eq!(find(text), [&known[..], &lines[..]].concat());
}

#[test]
fn the_list_of_addresses_says_that_the_map_does_not_know_a_call() {
    let words = |text: &str| {
        let (_, request) = facts_of(&[("src/lib.rs", text)]);
        request.not_followed.first().map(|own| own.text.clone())
    };
    let known = words(r#"fn r() -> Router { Router::new().route("/a", get(h)) } async fn h() {}"#);
    let some = words(
        r#"fn r() -> Router { Router::new().route("/a", get(h)).typed_get(h) } async fn h() {}"#,
    );
    let more = " The map does not know a route call of this app: addresses can be missing.";
    assert_eq!(some, known.map(|own| own + more));
}
