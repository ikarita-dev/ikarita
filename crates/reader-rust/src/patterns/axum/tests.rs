use crate::patterns::{lines, unit_of};

use super::*;

fn find(text: &str) -> Vec<String> {
    lines(&AxumRoute.find(
        &unit_of("api", &[("src/lib.rs", text)]),
        &mut Budget::default(),
    ))
}

#[test]
fn the_example_of_the_spec() {
    let text = r#"
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/products", get(products::list).post(products::create))
        .nest("/orders", Router::new().route("/{id}", get(orders::show)))
        .nest("/admin", admin::router())
}
"#;
    assert_eq!(
        find(text),
        [
            "GET /orders/{id} src/lib.rs:5",
            "GET /products src/lib.rs:4",
            "POST /products src/lib.rs:4",
        ]
    );
}

#[test]
fn nested_prefixes_a_slash_and_a_layer() {
    let text = r#"
fn r() {
    Router::new().nest(
        "/v1/",
        Router::new()
            .nest("/shop", Router::new().route("/", axum::routing::any(h).layer(l).put(p)))
            .route(":id", delete(d)),
    );
}
"#;
    assert_eq!(
        find(text),
        [
            "ANY /v1/shop src/lib.rs:6",
            "DELETE /v1:id src/lib.rs:7",
            "PUT /v1/shop src/lib.rs:6",
        ]
    );
}

#[test]
fn what_the_pattern_cannot_read() {
    let text = r#"
fn r(path: &str, m: MethodRouter) {
    Router::new()
        .route(path, get(h))
        .route("/a", m)
        .route("/b", on(MethodFilter::GET, h))
        .route("/c", get_service(s))
        .nest(PREFIX, Router::new().route("/d", get(h)))
        .merge(other())
        .route("/", get(root));
}
"#;
    assert_eq!(
        find(text),
        [
            "GET / src/lib.rs:10",
            "GET /d src/lib.rs:8",
            "! Axum routes or prefixes that are not a string literal src/lib.rs:4",
            "! Axum routes or prefixes that are not a string literal src/lib.rs:8",
            "! Axum routes with a method router that the map cannot read src/lib.rs:5",
            "! Axum routes with a method router that the map cannot read src/lib.rs:6",
            "! Axum routes with a method router that the map cannot read src/lib.rs:7",
        ]
    );
}

#[test]
fn test_items_and_macros_are_not_read() {
    let text = r#"
#[cfg(test)]
mod tests { fn r() { Router::new().route("/t", get(h)); } }
#[test]
fn t() { Router::new().route("/u", get(h)); }
fn m() { routes!(Router::new().route("/v", get(h))); }
"#;
    assert!(find(text).is_empty());
}

#[test]
fn the_budget_stops_the_pattern() {
    let text = r#"fn r() { Router::new().route("/a", get(h)).route("/b", get(h)); }"#;
    let unit = unit_of("api", &[("src/lib.rs", text)]);
    let mut budget = Budget::new(1, 100, 100);
    let found = AxumRoute.find(&unit, &mut budget);
    assert!(budget.is_spent());
    // The outer call is read first: `.route("/b", …)`.
    assert_eq!(lines(&found), ["GET /b src/lib.rs:1"]);
}

#[test]
fn a_long_prefix_over_many_routes_stops_at_the_budget() {
    let prefix = "p".repeat(1 << 20);
    let inner: Vec<&str> = (0..2000)
        .map(|_| "Router::new().route(\"/x\", get(h))")
        .collect();
    let text = format!(
        "fn r() {{ Router::new().nest(\"/{prefix}\", ({},)); }}",
        inner.join(", ")
    );
    let unit = unit_of("api", &[("src/lib.rs", &text)]);
    let started = std::time::Instant::now();
    let found = AxumRoute.find(&unit, &mut Budget::default());
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
    assert!(found.items.len() < 20);
}
