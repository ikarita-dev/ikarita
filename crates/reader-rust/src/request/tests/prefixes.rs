//! The prefix of each route when its router passes a trait, a tuple or a
//! `cfg` condition (33d, "The routes").

use super::routes;

fn find(text: &str) -> Vec<String> {
    routes(&[("src/lib.rs", text)])
}

#[test]
fn the_router_of_a_trait_is_the_one_of_the_type_that_the_call_gives() {
    let text = r#"
trait Source { fn more(&self) -> Router { Router::new().route("/none", get(h)) } }
struct Files;
struct Mail;
struct Plain;
impl Source for Files { fn more(&self) -> Router { Router::new().route("/disks", get(h)) } }
impl Source for Mail { fn more(&self) -> Router { Router::new().nest("/box", inbox()) } }
impl Source for Plain {}
fn inbox() -> Router { Router::new().route("/list", get(h)) }
fn all<T: Source>(source: T) -> Router {
    let more = source.more();
    Router::new().route("/new", post(h)).merge(more)
}
fn passed(source: impl Source) -> Router { all(source.clone()) }
fn app() -> Router {
    Router::new()
        .nest("/files", all(Files))
        .nest("/mail", passed(Mail))
        .nest("/plain", all(Plain))
}
"#;
    assert_eq!(
        find(text),
        [
            "GET /files/disks src/lib.rs:6",
            "GET /mail/box/list src/lib.rs:9",
            "GET /plain/none src/lib.rs:2",
            "POST /files/new src/lib.rs:12",
            "POST /mail/new src/lib.rs:12",
            "POST /plain/new src/lib.rs:12",
        ]
    );
}

#[test]
fn each_place_of_a_tuple_has_its_own_router() {
    let text = r#"
fn two() -> Result<(Router, Router, u32)> {
    let open = Router::new().route("/open", get(h));
    let closed = Router::new().route("/closed", get(h));
    Ok((open, closed, 1))
}
async fn app(on: bool) -> Result<Router> {
    let (open, closed) = {
        #[cfg(feature = "two")]
        if on {
            let (open, closed, _) = two().await?;
            (open.layer(l), closed)
        } else {
            (Router::new(), Router::new())
        }
        #[cfg(not(feature = "two"))]
        (Router::new(), Router::new())
    };
    Ok(Router::new().nest("/a", open).nest("/b", closed))
}
"#;
    assert_eq!(
        find(text),
        ["GET /a/open src/lib.rs:3", "GET /b/closed src/lib.rs:4",]
    );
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

#[test]
fn two_calls_of_a_function_that_takes_a_router_keep_their_routes() {
    let text = r#"
fn guarded(router: Router) -> Router { router.layer(l) }
fn one() -> Router { Router::new().route("/one", get(h)) }
fn two() -> Router { Router::new().route("/two", get(h)) }
fn app() -> Router {
    Router::new().nest("/v1", Router::new().merge(guarded(one())).merge(guarded(two())))
}
"#;
    assert_eq!(
        find(text),
        ["GET /v1/one src/lib.rs:3", "GET /v1/two src/lib.rs:4"]
    );
}

#[test]
fn a_router_that_is_a_service_keeps_its_prefix() {
    let text = r#"
fn app() -> Router {
    Router::new()
        .nest_service("/static", files())
        .nest_service("/raw", ServeDir::new("raw").fallback(ServeDir::new("old")))
}
fn files() -> Router { Router::new().route("/style.css", get(h)) }
"#;
    assert_eq!(find(text), ["GET /static/style.css src/lib.rs:7"]);
}

#[test]
fn each_version_of_a_function_keeps_the_prefix() {
    let text = r#"
#[cfg(feature = "paid")]
fn config() -> Router { Router::new().route("/token", post(h)) }
#[cfg(not(feature = "paid"))]
fn config() -> Router { Router::new().route("/logout", get(h)) }
fn app() -> Router { Router::new().nest("/config", config()) }
"#;
    assert_eq!(
        find(text),
        [
            "GET /config/logout src/lib.rs:5",
            "POST /config/token src/lib.rs:3",
        ]
    );
}

#[test]
fn a_type_that_the_code_does_not_say_is_each_one_with_the_trait() {
    let text = r#"
trait Part { fn routes(&self) -> Router; }
struct One;
struct Two;
impl Part for One { fn routes(&self) -> Router { Router::new().route("/one", get(h)) } }
impl Part for Two { fn routes(&self) -> Router { Router::new().route("/two", get(h)) } }
fn app(parts: Vec<Box<dyn Part>>) -> Router {
    let mut inner = Router::new();
    for part in parts { inner = inner.merge(part.routes()); }
    Router::new().nest("/parts", inner)
}
"#;
    assert_eq!(
        find(text),
        ["GET /parts/one src/lib.rs:5", "GET /parts/two src/lib.rs:6",]
    );
}

#[test]
fn a_router_of_a_function_that_is_a_value_has_an_open_start() {
    let page =
        r#"fn page() -> Router { Router::new().route("/", get(h)).route("/{*path}", get(h)) }"#;
    let app = "fn app(page: fn() -> Router) -> Router { Router::new().nest(\"/web\", page()) }";
    let passed = format!("{page}\n{app}\nfn main() {{ serve(app(page)); }}\n");
    assert_eq!(
        find(&passed),
        [
            "GET /… src/lib.rs:1",
            "GET /…/{*path} src/lib.rs:1",
            "! Axum routes of a function that the code passes as a value: the map cannot read the start of their address, and shows it as `…` src/lib.rs:1",
        ]
    );
    // A call of the function itself says that there is no prefix.
    let called = format!("{passed}fn other() {{ serve(page()); }}\n");
    assert_eq!(
        find(&called),
        ["GET / src/lib.rs:1", "GET /{*path} src/lib.rs:1"]
    );
}

#[test]
fn a_route_behind_a_constant_of_a_type_is_in_the_list_of_what_is_not_read() {
    let text = r#"
trait Source { const HAS_TEST: bool; }
fn all<T: Source>(source: T, config: Config) -> Router {
    let mut router = Router::new().route("/new", post(h));
    if config.lists { router = router.route("/list", get(h)); }
    if !T::HAS_TEST { router } else { router.route("/test", post(h)) }
}
"#;
    assert_eq!(
        find(text),
        [
            "GET /list src/lib.rs:5",
            "POST /new src/lib.rs:4",
            "POST /test src/lib.rs:6",
            "! Axum routes behind a condition on a type: the map shows them for each type, also when the app does not have them src/lib.rs:6",
        ]
    );
}
