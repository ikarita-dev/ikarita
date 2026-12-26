//! A stand-in for the part of the API of GitHub that the CI job of the
//! comment uses (37b): the comments of one pull request, on `localhost`. No
//! test sends a request to GitHub.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

/// The head of the pull request.
pub const HEAD: &str = "1111111222222233333334444444555555566666";
pub const TOKEN: &str = "a-token-of-a-test";
const BOT: &str = "github-actions[bot]";
const BASE: &str = "/repos/a/shop";

/// What the stand-in has and saw.
#[derive(Default)]
pub struct State {
    /// The comments, the oldest first.
    pub comments: Vec<Value>,
    pub head: String,
    /// Each request: the method and the path.
    pub requests: Vec<String>,
    /// The answers with an error: the method, the status, and how many times.
    pub errors: Vec<(&'static str, u16, usize)>,
}

pub struct GitHub {
    pub origin: String,
    state: Arc<Mutex<State>>,
}

impl GitHub {
    /// Starts the stand-in with these comments: the account, its type and
    /// the text.
    pub fn with(comments: &[(&str, &str, &str)]) -> Self {
        let comments = comments.iter().zip(1..);
        let comments = comments.map(|((login, kind, body), id)| comment(id, login, kind, body));
        let state = Arc::new(Mutex::new(State {
            comments: comments.collect(),
            head: HEAD.to_owned(),
            ..State::default()
        }));
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
        let port = listener.local_addr().expect("an address").port();
        let own = Arc::clone(&state);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                answer(stream, &mut own.lock().expect("the state"));
            }
        });
        GitHub {
            origin: format!("http://127.0.0.1:{port}"),
            state,
        }
    }

    pub fn change(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.state.lock().expect("the state"));
    }

    /// The comments: the identifier and the text.
    pub fn comments(&self) -> Vec<(u64, String)> {
        let state = self.state.lock().expect("the state");
        let own = |comment: &Value| {
            let body = comment["body"].as_str().unwrap_or_default();
            (comment["id"].as_u64().expect("a number"), body.to_owned())
        };
        state.comments.iter().map(own).collect()
    }

    /// The requests that can change something.
    pub fn writes(&self) -> Vec<String> {
        let state = self.state.lock().expect("the state");
        let all = state.requests.iter();
        all.filter(|own| !own.starts_with("GET")).cloned().collect()
    }
}

fn comment(id: u64, login: &str, kind: &str, body: &str) -> Value {
    json!({ "id": id, "user": { "login": login, "type": kind }, "body": body })
}

/// The answer to one request.
fn answer(mut stream: TcpStream, state: &mut State) {
    let mut bytes = Vec::new();
    let mut buffer = [0_u8; 65536];
    let (head, length, start) = loop {
        let read = stream.read(&mut buffer).expect("the request");
        assert!(read > 0, "a whole request");
        bytes.extend_from_slice(&buffer[..read]);
        if let Some(end) = bytes.windows(4).position(|four| four == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&bytes[..end]).into_owned();
            let lower = head.to_lowercase();
            let length = lower.split("content-length: ").nth(1);
            let length = length.and_then(|rest| rest.lines().next());
            break (head, length.map_or(0, |n| n.parse().unwrap()), end + 4);
        }
        // curl waits for this line before it sends a long text.
    };
    if head.to_lowercase().contains("expect: 100-continue") {
        let _ = stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
    }
    while bytes.len() < start + length {
        let read = stream.read(&mut buffer).expect("the text");
        bytes.extend_from_slice(&buffer[..read]);
    }
    let mut words = head.split(' ');
    let (method, path) = (words.next().unwrap(), words.next().unwrap());
    state.requests.push(format!("{method} {path}"));
    let (status, body) = if head.contains(&format!("Authorization: Bearer {TOKEN}\r\n")) {
        reply(state, method, path, &bytes[start..])
    } else {
        (401, json!({}))
    };
    let body = body.to_string();
    let size = body.len();
    let _ = write!(
        stream,
        "HTTP/1.1 {status} X\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n{body}"
    );
}

fn reply(state: &mut State, method: &str, path: &str, sent: &[u8]) -> (u16, Value) {
    let error = state.errors.iter_mut();
    let mut error = error.filter(|(own, _, left)| *own == method && *left > 0);
    if let Some((_, status, left)) = error.next() {
        *left -= 1;
        return (*status, json!({ "message": "an error" }));
    }
    let sent: Value = serde_json::from_slice(sent).unwrap_or_default();
    let text = sent["body"].as_str().unwrap_or_default();
    if text.chars().count() > 65_536 {
        return (422, json!({ "message": "body is too long" }));
    }
    let path = path.strip_prefix(BASE).expect("the repository");
    if let Some(query) = path.strip_prefix("/issues/7/comments?per_page=100&page=") {
        let page: usize = query.parse().expect("a number");
        let page = state.comments.iter().skip((page - 1) * 100).take(100);
        return (200, page.cloned().collect());
    }
    if path == "/pulls/7" {
        return (200, json!({ "head": { "sha": state.head } }));
    }
    if (method, path) == ("POST", "/issues/7/comments") {
        let id = state.comments.len() as u64 + 1;
        state.comments.push(comment(id, BOT, "Bot", text));
        return (201, json!({}));
    }
    let id = path.strip_prefix("/issues/comments/").expect("a comment");
    let id: u64 = id.parse().expect("a number");
    let at = state.comments.iter().position(|own| own["id"] == id);
    let at = at.expect("the comment exists");
    if method == "DELETE" {
        state.comments.remove(at);
        return (204, json!({}));
    }
    assert_eq!(method, "PATCH");
    state.comments[at]["body"] = text.into();
    (200, json!({}))
}
