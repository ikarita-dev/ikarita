use crate::patterns::{lines, unit_of};

use super::*;

fn found(text: &str) -> (Vec<String>, Vec<String>) {
    let unit = unit_of("w", &[("src/lib.rs", text)]);
    let (found, handlers) = WorkerRouter.find_with_handlers(&unit, &mut Budget::default());
    let handlers = handlers
        .iter()
        .map(|(at, path)| format!("{} {}", found.items[*at].label, path.segments.join("::")))
        .collect();
    (lines(&found), handlers)
}

#[test]
fn each_method_its_word_and_the_async_form() {
    let text = r#"
fn f() {
    Router::new()
        .get("/a", a)
        .post_async("/b", b)
        .put("/c", c)
        .patch_async("/d", d)
        .delete("/e", e)
        .head("/f", f)
        .options("/g", g)
        .connect("/h", h)
        .trace_async("/i", i)
        .on("/j", j)
        .on_async("/k", k)
        .or_else_any_method("/l", l)
        .or_else_any_method_async("/m", m)
        .run(req, env);
}
"#;
    let (lines, _) = found(text);
    assert_eq!(
        lines,
        [
            "ANY /j src/lib.rs:13",
            "ANY /k src/lib.rs:14",
            "ANY /l src/lib.rs:15",
            "ANY /m src/lib.rs:16",
            "CONNECT /h src/lib.rs:11",
            "DELETE /e src/lib.rs:8",
            "GET /a src/lib.rs:4",
            "HEAD /f src/lib.rs:9",
            "OPTIONS /g src/lib.rs:10",
            "PATCH /d src/lib.rs:7",
            "POST /b src/lib.rs:5",
            "PUT /c src/lib.rs:6",
            "TRACE /i src/lib.rs:12",
        ]
    );
}

#[test]
fn with_data_the_full_path_run_await_and_the_path_as_written() {
    let text = r#"
async fn fetch(req: Request, env: Env) -> Result<Response> {
    worker::Router::with_data(State::default())
        .get_async("/items/:id", items::show)
        .get("/files/*path", files)
        .get("/one", |_, _| Response::empty())
        .run(req, env)
        .await
}
"#;
    let (lines, handlers) = found(text);
    assert_eq!(
        lines,
        [
            "GET /files/*path src/lib.rs:5",
            "GET /items/:id src/lib.rs:4",
            "GET /one src/lib.rs:6",
        ]
    );
    assert_eq!(
        handlers,
        ["GET /items/:id items::show", "GET /files/*path files"]
    );
}

#[test]
fn no_match_for_an_axum_chain_a_router_held_by_a_name_or_new_with_an_argument() {
    let text = r#"
fn f(r: Router<()>) -> Router<()> {
    let axum = axum::Router::new().route("/a", get(a));
    let held = Router::new();
    held.get("/b", b);
    let _ = Router::new(1).get("/c", c);
    let _ = Router::with_data().get("/d", d);
    let _ = Other::new().get("/e", e);
    r.get("/admin", show)
}
"#;
    assert_eq!(found(text), (Vec::<String>::new(), Vec::<String>::new()));
}

#[test]
fn a_path_that_is_not_a_literal_gives_the_entry_at_the_method() {
    let text = "fn f() {\n    Router::new()\n        .get_async(ITEMS_PATH, items::list)\n        .get(&format!(\"/x\"), x)\n        .get(\"/ok\", ok);\n}\n";
    let (lines, handlers) = found(text);
    assert_eq!(
        lines,
        [
            "GET /ok src/lib.rs:5",
            "! worker::Router routes that are not a string literal src/lib.rs:3",
            "! worker::Router routes that are not a string literal src/lib.rs:4",
        ]
    );
    assert_eq!(handlers, ["GET /ok ok"]);
}

#[test]
fn a_router_inside_a_closure_argument_and_no_route_in_a_test_item() {
    let text = r#"
fn f() {
    run(|| Router::new().get("/inner", inner));
}
#[cfg(test)]
fn t() { Router::new().get("/test", t); }
"#;
    assert_eq!(found(text).0, ["GET /inner src/lib.rs:3"]);
}

#[test]
fn the_pattern_stops_at_its_budget_and_a_long_chain_is_walked_one_time() {
    let unit = unit_of(
        "x",
        &[(
            "src/lib.rs",
            "fn f() { Router::new().get(\"/a\", a).get(\"/b\", b); }\n",
        )],
    );
    let mut budget = Budget::new(1, 100, 100);
    let (found, handlers) = WorkerRouter.find_with_handlers(&unit, &mut budget);
    assert_eq!(found.items.len(), 1);
    assert_eq!(handlers.len(), 1);
    assert!(budget.is_spent());
    let mut chain = String::from("fn f() { Router::new()");
    for at in 0..2000 {
        chain.push_str(&format!(".get(\"/{at}\", h)"));
    }
    chain.push_str("; }\n");
    let unit = unit_of("x", &[("src/lib.rs", chain.as_str())]);
    let found = WorkerRouter.find(&unit, &mut Budget::default());
    assert_eq!(found.items.len(), 2000);
}
