//! The HTTP/1.1 of the local server (23b, D348): one request on one
//! connection, read with limits of size and time, and one answer with
//! `Connection: close`. No keep-alive, no chunked body.

use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

/// The most bytes of the head of a request (23b, "Safety", rule 4).
pub const HEAD_LIMIT: usize = 8 * 1024;
/// The time to read one request.
pub const READ_TIME: Duration = Duration::from_secs(10);

/// One request: the method, the path, the headers (names in lower case)
/// and the body.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Request {
    /// The value of the header with this name (lower case), when it is
    /// there one time.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        let mut found = self.headers.iter().filter(|(key, _)| key == name);
        let first = found.next().map(|(_, value)| value.as_str());
        if found.next().is_some() { None } else { first }
    }

    /// True when the request has a header with this name.
    #[must_use]
    pub fn has(&self, name: &str) -> bool {
        self.headers.iter().any(|(key, _)| key == name)
    }
}

/// Reads one request from the connection: the head up to its empty line,
/// at most `HEAD_LIMIT` bytes, then a body of `Content-Length` bytes, at
/// most `body_limit(method, path)`; all in `READ_TIME`. `None` when a
/// limit or the form refuses it: then the connection closes.
pub fn read_request<R: Read>(
    stream: &mut R,
    mut set_time: impl FnMut(Duration) -> io::Result<()>,
    body_limit: impl Fn(&str, &str) -> usize,
) -> Option<Request> {
    let start = Instant::now();
    let left = || {
        let left = READ_TIME.checked_sub(start.elapsed())?;
        (!left.is_zero()).then_some(left)
    };
    let mut bytes: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 4096];
    let end = loop {
        if let Some(at) = find(&bytes, b"\r\n\r\n") {
            break at;
        }
        if bytes.len() > HEAD_LIMIT {
            return None;
        }
        set_time(left()?).ok()?;
        let count = stream.read(&mut chunk).ok()?;
        if count == 0 {
            return None;
        }
        bytes.extend_from_slice(&chunk[..count]);
    };
    if end + 4 > HEAD_LIMIT {
        return None;
    }
    let head = std::str::from_utf8(&bytes[..end]).ok()?;
    let mut lines = head.split("\r\n");
    let mut first = lines.next()?.split(' ');
    let (method, path, version) = (first.next()?, first.next()?, first.next()?);
    if first.next().is_some() || version != "HTTP/1.1" && version != "HTTP/1.0" {
        return None;
    }
    let mut request = Request {
        method: method.to_owned(),
        path: path.to_owned(),
        ..Request::default()
    };
    for line in lines {
        let (name, value) = line.split_once(':')?;
        request
            .headers
            .push((name.trim().to_ascii_lowercase(), value.trim().to_owned()));
    }
    if request.has("transfer-encoding") {
        return None;
    }
    let length: usize = match request.header("content-length") {
        Some(text) => text.parse().ok()?,
        None if request.has("content-length") => return None,
        None => 0,
    };
    if length > body_limit(method, path) {
        return None;
    }
    let mut body = bytes[end + 4..].to_vec();
    while body.len() < length {
        set_time(left()?).ok()?;
        let count = stream.read(&mut chunk).ok()?;
        if count == 0 {
            return None;
        }
        body.extend_from_slice(&chunk[..count]);
    }
    if body.len() != length {
        return None;
    }
    request.body = body;
    Some(request)
}

fn find(bytes: &[u8], needle: &[u8]) -> Option<usize> {
    bytes
        .windows(needle.len())
        .position(|window| window == needle)
}

/// One answer: its status, its type and its body.
#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub kind: &'static str,
    pub body: Vec<u8>,
    /// The content policy of the answer.
    pub policy: String,
    /// The path where the browser goes next (`303`).
    pub next: Option<String>,
}

impl Answer {
    /// An answer with no body.
    #[must_use]
    pub fn empty(status: u16) -> Self {
        Answer {
            status,
            kind: "",
            body: Vec::new(),
            policy: "default-src 'none'".to_owned(),
            next: None,
        }
    }

    /// A JSON answer.
    #[must_use]
    pub fn json(status: u16, value: &serde_json::Value) -> Self {
        Answer {
            status,
            kind: "application/json",
            body: value.to_string().into_bytes(),
            policy: "default-src 'none'".to_owned(),
            next: None,
        }
    }
}

/// The words of a status.
fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        303 => "See Other",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        410 => "Gone",
        421 => "Misdirected Request",
        422 => "Unprocessable Content",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        504 => "Gateway Timeout",
        _ => "Status",
    }
}

/// The bytes of an answer, with the headers of 23b ("Safety", rule 7).
#[must_use]
pub fn answer_bytes(answer: &Answer) -> Vec<u8> {
    let mut head = format!("HTTP/1.1 {} {}\r\n", answer.status, reason(answer.status));
    if !answer.kind.is_empty() {
        head.push_str(&format!("Content-Type: {}\r\n", answer.kind));
    }
    if let Some(next) = &answer.next {
        head.push_str(&format!("Location: {next}\r\n"));
    }
    head.push_str(&format!(
        "Content-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: {}\r\n\r\n",
        answer.body.len(),
        answer.policy
    ));
    let mut bytes = head.into_bytes();
    bytes.extend_from_slice(&answer.body);
    bytes
}

/// Writes the answer and closes the connection; a failure changes
/// nothing (the browser went away).
pub fn send(stream: &mut TcpStream, answer: &Answer) {
    let _ = stream.set_write_timeout(Some(READ_TIME));
    let _ = stream.write_all(&answer_bytes(answer));
    let _ = stream.flush();
    let _ = stream.shutdown(std::net::Shutdown::Both);
}
