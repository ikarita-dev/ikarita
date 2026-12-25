use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ikarita_model::{ParseChannel, ParseStop};

use super::*;
use crate::code::PATHS;
use crate::patterns::worker_router::WorkerRouter;
use crate::source::Sources;

/// The crate of the example of the pattern `axum-route`.
fn root() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/examples/rust-pattern-axum-route/repo/crates/api")
}

/// A channel that serves each request with the server of the reader, as
/// the parse child does, or gives a fixed answer.
struct Fake {
    answer: Option<Result<Vec<u8>, ParseStop>>,
    requests: Arc<Mutex<Vec<String>>>,
}

impl ParseChannel for Fake {
    fn ask(&mut self, request: &[u8], limit: Duration) -> Result<Vec<u8>, ParseStop> {
        assert_eq!(limit, Duration::from_secs(60));
        let text = String::from_utf8(request.to_vec()).expect("a request in UTF-8");
        assert!(!text.contains('\n'));
        self.requests.lock().expect("the list").push(text);
        match &self.answer {
            Some(answer) => answer.clone(),
            None => Ok(serve_request(&root(), request).reply),
        }
    }
}

fn sources(answer: Option<Result<Vec<u8>, ParseStop>>) -> (Sources, Arc<Mutex<Vec<String>>>) {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let fake = Fake {
        answer,
        requests: Arc::clone(&requests),
    };
    (
        Sources::with_parser(Parser::new(root(), Some(Box::new(fake)))),
        requests,
    )
}

#[test]
fn a_file_through_the_channel_gives_the_same_facts_and_summaries() {
    let (mut through, requests) = sources(None);
    let mut here = Sources::new(root());
    for sources in [&mut through, &mut here] {
        sources.summarize(vec![&WorkerRouter]);
        sources.follow(true);
    }
    let a = through.get("src/routes/mod.rs");
    let b = here.get("src/routes/mod.rs");
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
    assert!(!a.items.is_empty());
    assert_eq!(through.summed(), 1);
    assert_eq!(here.summed(), 1);
    let (a, b) = (through.outlines(), here.outlines());
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
    assert_eq!(a["src/routes/mod.rs"].functions.len(), 1);
    let requests = requests.lock().expect("the list").clone();
    assert_eq!(
        requests,
        [r#"{"path":"src/routes/mod.rs","patterns":["worker-router"],"file":true,"outline":true}"#]
    );
    assert!(through.failure().is_none());
}

#[test]
fn a_file_whose_child_stops_is_a_file_that_a_limit_refuses() {
    let (mut sources, _) = sources(Some(Err(ParseStop::Stopped)));
    sources.summarize(vec![&WorkerRouter]);
    let file = sources.get("src/routes/mod.rs");
    assert!(file.syntax_error && file.refused);
    assert!(file.items.is_empty());
    assert_eq!(sources.summed(), 0);
    assert!(sources.failure().is_none());
}

#[test]
fn a_failed_child_or_a_reply_that_is_not_valid_is_a_failure() {
    let failed = ParseStop::Failed {
        message: "the parse child did not start: x".to_owned(),
    };
    let (mut sources, _) = sources(Some(Err(failed)));
    assert!(sources.get("src/lib.rs").refused);
    assert_eq!(sources.failure(), Some("the parse child did not start: x"));
    let (mut sources, _) = sources_with(b"{\"file\":3}");
    assert!(sources.get("src/lib.rs").refused);
    let failure = sources.failure().unwrap_or_default();
    assert!(failure.contains("not valid"), "{failure}");
    let (mut sources, _) = sources_with(br#"{"Err":"a pattern that does not exist: x"}"#);
    sources.get("src/lib.rs");
    assert_eq!(sources.failure(), Some("a pattern that does not exist: x"));
}

fn sources_with(reply: &[u8]) -> (Sources, Arc<Mutex<Vec<String>>>) {
    sources(Some(Ok(reply.to_vec())))
}

#[test]
fn the_server_counts_the_tokens_and_refuses_a_request_that_is_not_valid() {
    let request = br#"{"path":"src/lib.rs","patterns":[],"file":true,"outline":false}"#;
    let served = serve_request(&root(), request);
    assert!(served.work > 10);
    let served = serve_request(&root(), b"not json");
    let reply: Result<Reply, String> = serde_json::from_slice(&served.reply).expect("JSON");
    assert!(reply.is_err());
    assert_eq!(served.work, 0);
    let unknown = br#"{"path":"src/lib.rs","patterns":["none"],"file":true,"outline":false}"#;
    let reply: Result<Reply, String> =
        serde_json::from_slice(&serve_request(&root(), unknown).reply).expect("JSON");
    assert_eq!(
        reply.err().as_deref(),
        Some("a pattern that does not exist: none")
    );
}

/// A file with `count` different paths in one function, and as many in
/// a test module, which do not count.
fn paths(count: usize) -> String {
    let body: String = (0..count).map(|at| format!("a{at}::b;")).collect();
    format!("fn f() {{ {body} }}\n#[cfg(test)]\nmod tests {{ fn g() {{ {body} }} }}\n")
}

#[test]
fn a_file_keeps_at_most_the_budget_of_paths() {
    let (reply, _) = reply_of("src/a.rs", paths(PATHS).as_bytes(), &[], true, false);
    let file = reply.file.expect("the facts");
    assert!(!file.over_paths);
    assert_eq!(file.code.paths.len(), PATHS);
    let (reply, _) = reply_of("src/a.rs", paths(PATHS + 1).as_bytes(), &[], true, false);
    let file = reply.file.expect("the facts");
    assert!(file.over_paths);
    assert_eq!(file.code.paths.len(), PATHS);
    assert_eq!(
        file.code
            .paths
            .first()
            .map(|path| path.segments.join("::"))
            .as_deref(),
        Some("a0::b")
    );
    // A test module keeps no code.
    let tests = file.items.first().and_then(|item| item.body.as_ref());
    assert!(tests.is_some_and(|body| body.code.paths.is_empty()));
}

#[test]
fn the_budget_counts_the_paths_of_each_scope_of_the_file() {
    let half = PATHS / 2;
    let inner: String = (0..=half).map(|at| format!("b{at}::c;")).collect();
    let outer: String = (0..half).map(|at| format!("a{at}::b;")).collect();
    let text = format!("mod m {{ fn g() {{ {inner} }} }}\nfn f() {{ {outer} }}\n");
    let (reply, _) = reply_of("src/a.rs", text.as_bytes(), &[], true, false);
    let file = reply.file.expect("the facts");
    assert!(file.over_paths);
    let body = file.items.first().and_then(|item| item.body.as_ref());
    // The module written inside the file comes first.
    assert_eq!(body.map(|body| body.code.paths.len()), Some(half + 1));
    assert_eq!(file.code.paths.len(), PATHS - half - 1);
}

#[test]
fn a_file_of_deeply_nested_modules_goes_through_the_channel() {
    // A deep reply: one level of the value for each module.
    let nested = format!("{}{}", "mod a {\n".repeat(3_000), "}\n".repeat(3_000));
    let (through, here) = ikarita_model::on_large_stack("test", crate::stack::STACK, move || {
        let (mut through, _) = sources(Some(Ok(serve_text(&nested))));
        let mut here = Sources::from_texts(&[("src/lib.rs", nested.as_str())]);
        let file = format!("{:?}", through.get("src/lib.rs"));
        assert!(through.failure().is_none(), "{:?}", through.failure());
        (file, format!("{:?}", here.get("src/lib.rs")))
    })
    .expect("the thread starts");
    assert_eq!(through, here);
}

/// The reply of the server for a text as the file `src/lib.rs`.
fn serve_text(text: &str) -> Vec<u8> {
    let (reply, _) = reply_of("src/lib.rs", text.as_bytes(), &[], true, false);
    serde_json::to_vec(&Ok::<Reply, String>(reply)).expect("JSON")
}
