//! The prefix of each route when its router passes a trait, a tuple or a
//! `cfg` condition (33d, "The routes").

use super::routes;

fn find(text: &str) -> Vec<String> {
    routes(&[("src/lib.rs", text)])
}

#[test]
fn the_fallback_of_a_method_router_answers_its_own_path() {
    let text = r#"
fn hooks() -> Router {
    Router::new()
        .route("/in", post(h).fallback(other))
        .route("/out", { head(h).fallback(other) })
}
fn app() -> Router { Router::new().nest("/hooks", hooks()).fallback(page) }
"#;
    assert_eq!(
        find(text),
        [
            "ANY /* src/lib.rs:7",
            "ANY /hooks/in src/lib.rs:4",
            "ANY /hooks/out src/lib.rs:5",
            "HEAD /hooks/out src/lib.rs:5",
            "POST /hooks/in src/lib.rs:4",
        ]
    );
}
