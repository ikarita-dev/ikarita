//! The routes of axum (33d, "The routes").

use super::{facts_of, routes};

fn find(text: &str) -> Vec<String> {
    routes(&[("src/lib.rs", text)])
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
mod admin {
    pub fn router() -> Router<AppState> { Router::new().route("/users", get(users)) }
}
"#;
    assert_eq!(
        find(text),
        [
            "GET /admin/users src/lib.rs:9",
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
            .route("/{id}", delete(d)),
    );
}
"#;
    assert_eq!(
        find(text),
        [
            "ANY /v1/shop src/lib.rs:6",
            "DELETE /v1/{id} src/lib.rs:7",
            "PUT /v1/shop src/lib.rs:6",
        ]
    );
}

#[test]
fn what_the_reader_cannot_read() {
    let text = r#"
fn r(path: &str, m: MethodRouter) {
    Router::new()
        .route(path, get(h))
        .route("/a", m)
        .route("/b", on(filter, h))
        .route("/c", get_service(s))
        .nest(PREFIX, Router::new().route("/d", get(h)))
        .merge(other())
        .route("/", get(root));
}
"#;
    let not_fixed = "! Axum routes or prefixes that are not a string literal or a string constant";
    let not_read = "! Axum routes with a method router that the map cannot read";
    assert_eq!(
        find(text),
        [
            "GET / src/lib.rs:10".to_owned(),
            "GET /…/d src/lib.rs:8".to_owned(),
            format!("{not_fixed} src/lib.rs:4"),
            format!("{not_fixed} src/lib.rs:8"),
            format!("{not_read} src/lib.rs:5"),
            format!("{not_read} src/lib.rs:6"),
            format!("{not_read} src/lib.rs:7"),
        ]
    );
}

#[test]
fn a_path_can_be_a_constant() {
    let text = r#"
const BASE: &str = "/books";
const ONE: &str = concat!("/books", "/{id}");
struct Loans;
impl Loans { const PATH: &'static str = "/loans"; }
fn r() {
    Router::new()
        .route(BASE, get(h))
        .route(ONE, get(h))
        .route(Loans::PATH, get(h))
        .route(&format!("{BASE}/new"), get(h))
        .nest(paths::ADMIN, Router::new().route("/", get(h)));
}
mod paths { pub const ADMIN: &str = "/admin"; }
"#;
    assert_eq!(
        find(text),
        [
            "GET /admin src/lib.rs:12",
            "GET /books src/lib.rs:8",
            "GET /books/new src/lib.rs:11",
            "GET /books/{id} src/lib.rs:9",
            "GET /loans src/lib.rs:10",
        ]
    );
}

#[test]
fn routers_pass_through_variables_functions_and_conditions() {
    let text = r#"
fn main() {
    let mut app = Router::new().route("/a", get(h));
    if cfg.more { app = app.merge(more()); }
    let inner = guarded(Router::new().route("/b", post(h)));
    app = app.nest("/in", inner).fallback(missing);
    serve(app.with_state(state));
}
fn more() -> Router { return Router::new().route("/m", get(h)); }
fn guarded(router: Router<S>) -> Router<S> { Router::new().nest("/safe", router).layer(l) }
fn twice() -> Router { Router::new().nest("/x", more()).nest("/y", more()) }
"#;
    assert_eq!(
        find(text),
        [
            "ANY /* src/lib.rs:6",
            "GET /a src/lib.rs:3",
            "GET /m src/lib.rs:9",
            "GET /x/m src/lib.rs:9",
            "GET /y/m src/lib.rs:9",
            "POST /in/safe/b src/lib.rs:5",
        ]
    );
}

#[test]
fn a_method_of_the_app_can_take_a_router() {
    let text = r#"
struct Guard;
impl Guard {
    fn around(&self, name: &str, router: Router) -> Router { Router::new().nest("/safe", router) }
}
fn r(guard: Guard) -> Router { guard.around("x", Router::new().route("/a", get(h))) }
"#;
    assert_eq!(find(text), ["GET /safe/a src/lib.rs:6"]);
}

#[test]
fn a_method_filter_and_a_function_that_gives_a_method_router() {
    let text = r#"
fn r() {
    Router::new()
        .route("/a", on(MethodFilter::PATCH, h))
        .route("/b", both());
}
fn both() -> MethodRouter { get(h).put(h) }
"#;
    assert_eq!(
        find(text),
        [
            "GET /b src/lib.rs:5",
            "PATCH /a src/lib.rs:4",
            "PUT /b src/lib.rs:5",
        ]
    );
}

#[test]
fn a_function_that_calls_itself_ends() {
    let text = r#"
fn a() -> Router { Router::new().route("/a", get(h)).nest("/b", b()) }
fn b() -> Router { Router::new().route("/b", get(h)).nest("/a", a()) }
"#;
    assert!(!find(text).is_empty());
}

#[test]
fn test_items_are_not_read() {
    let text = r#"
#[cfg(test)]
mod tests { fn r() { Router::new().route("/t", get(h)); } }
#[test]
fn t() { Router::new().route("/u", get(h)); }
"#;
    assert!(find(text).is_empty());
}

#[test]
fn many_routes_under_a_long_prefix_stop_at_the_budget() {
    let prefix = "p".repeat(1 << 20);
    let inner = "fn i() -> Router { Router::new()".to_owned()
        + &(0..2000)
            .map(|at| format!(".route(\"/{at}\", get(h))"))
            .collect::<String>()
        + "}";
    let text = format!("fn r() {{ Router::new().nest(\"/{prefix}\", i()); }}\n{inner}");
    let started = std::time::Instant::now();
    let found = find(&text);
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
    assert!(found.len() < 20);
    assert!(found.iter().any(|line| line.starts_with("! ")));
}

#[test]
fn a_router_that_doubles_at_each_function_stops_at_the_budget() {
    let mut text = "fn f0() -> Router { Router::new().route(\"/a\", get(h)) }\n".to_owned();
    for at in 1..60 {
        let before = at - 1;
        text += &format!(
            "fn f{at}() -> Router {{ Router::new().nest(\"/x\", f{before}()).nest(\"/y\", f{before}()) }}\n"
        );
    }
    let started = std::time::Instant::now();
    find(&text);
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
}

#[test]
fn the_module_of_the_handler_owns_the_route() {
    let (facts, request) = super::facts_of(&[
        (
            "src/lib.rs",
            "mod a;\nmod b;\nfn r() { Router::new().route(\"/a\", get(a::show)).route(\"/b\", get(b::page)); }",
        ),
        ("src/a.rs", "pub async fn show() {}"),
        ("src/b.rs", "mod page;\npub use page::page;"),
        ("src/b/page.rs", "pub async fn page() {}"),
    ]);
    let owners: Vec<_> = request
        .starts
        .iter()
        .map(|start| {
            let to = start.to.as_ref().expect("a handler");
            (start.owner.to_string(), to.path.as_str())
        })
        .collect();
    assert_eq!(
        owners,
        [
            ("module:app::a".to_owned(), "src/a.rs"),
            ("module:app::b::page".to_owned(), "src/b/page.rs"),
        ]
    );
    let with_routes = facts
        .parts
        .iter()
        .filter(|part| !part.entry_points.is_empty());
    assert_eq!(with_routes.count(), 2);
}

#[test]
fn a_route_passes_each_file_that_joins_its_routers() {
    let (_, request) = facts_of(&[
        (
            "src/lib.rs",
            "mod shop;\nmod items;\nfn r() { Router::new().nest(\"/shop\", shop::router()).route(\"/up\", get(up)); }\nfn up() {}",
        ),
        (
            "src/shop.rs",
            "pub fn router() -> Router { Router::new().merge(crate::items::router()) }",
        ),
        (
            "src/items.rs",
            "pub fn router() -> Router { Router::new().route(\"/list\", get(list)) }\nfn list() {}",
        ),
    ]);
    let files = request.starts.iter().map(|start| {
        let through: Vec<&str> = start.through.iter().map(String::as_str).collect();
        format!("{} {} {}", start.label, start.way_in, through.join(" "))
    });
    let mut files: Vec<String> = files.collect();
    files.sort();
    assert_eq!(
        files,
        [
            "GET /shop/list src/lib.rs src/items.rs src/shop.rs",
            "GET /up src/lib.rs "
        ]
    );
}

#[test]
fn a_function_that_gets_the_handler_gives_the_route_its_code() {
    let (_, request) = facts_of(&[(
        "src/lib.rs",
        "fn page<H: Handler<T>>(m: &Metrics, handler: H) -> MethodRouter { named(m, None, handler) }
        fn named<H>(m: &Metrics, name: Option<&str>, handler: H) -> MethodRouter where H: Handler<T> { get(handler).layer(x(m, |r| r)) }
        fn r(m: &Metrics) {
            Router::new()
                .route(\"/list\", page(m, list))
                .route(\"/both\", page(m, list).post(add))
                .route(\"/text\", page(m, || async { help() }));
        }
        fn list() {} fn add() {} fn help() {}",
    )]);
    let starts = request.starts.iter().map(|start| {
        let to = start.to.as_ref().and_then(|to| to.member.as_deref());
        format!("{} {}", start.label, to.unwrap_or("-"))
    });
    let mut starts: Vec<String> = starts.collect();
    starts.sort();
    assert_eq!(
        starts,
        [
            "GET /both list",
            "GET /list list",
            "GET /text closure at line 7",
            "POST /both add"
        ]
    );
    assert!(
        request
            .steps
            .iter()
            .any(|own| own.to.member.as_deref() == Some("help"))
    );
}

#[test]
fn a_router_that_is_not_known_does_not_hide_the_others() {
    let found = routes(&[(
        "src/lib.rs",
        "fn r() { Router::new().nest(\"/api\", Router::new().nest(\"/a\", a()).nest(\"/b\", other::b()).nest(\"/c\", c())) }
        fn a() -> Router { Router::new().route(\"/one\", get(h)) }
        fn c() -> Router { Router::new().route(\"/two\", get(h)) } fn h() {}",
    )]);
    assert_eq!(
        found,
        ["GET /api/a/one src/lib.rs:2", "GET /api/c/two src/lib.rs:3"]
    );
}

#[test]
fn a_router_that_a_cfg_condition_chooses_keeps_its_prefix() {
    let found = routes(&[(
        "src/lib.rs",
        "fn r() { Router::new().nest(\"/api\", { #[cfg(feature = \"x\")] { x() } #[cfg(not(feature = \"x\"))] { Router::new() } }) }
        fn x() -> Router { Router::new().route(\"/one\", get(h)) } fn h() {}",
    )]);
    assert_eq!(found, ["GET /api/one src/lib.rs:2"]);
}
