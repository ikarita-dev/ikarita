//! Small servers on `localhost` for the tests of `share` and `unshare`:
//! one that records each request and passes it to the local service, so
//! that a test sees the request that the service receives (14c, "Tests",
//! 2); one that answers with fixed bytes (an address that answers HTML);
//! one that never answers (a time-out); and a port where nothing listens.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// What the server does with each request.
#[derive(Clone)]
pub enum Reply {
    /// Passes the request to the service on this port, and its answer back.
    Forward(u16),
    /// Answers these bytes.
    Raw(Vec<u8>),
    /// Reads the request and answers nothing for this long.
    Silent(Duration),
}

/// One server, with the requests that it received.
pub struct Fake {
    pub port: u16,
    requests: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl Fake {
    /// Starts a server that runs until the test process ends.
    pub fn start(reply: Reply) -> Fake {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
        let port = listener.local_addr().expect("an address").port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&requests);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let reply = reply.clone();
                let seen = Arc::clone(&seen);
                std::thread::spawn(move || serve(stream, &reply, &seen));
            }
        });
        Fake { port, requests }
    }

    /// The origin of the server.
    pub fn origin(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// Each request that the server received, as bytes.
    pub fn requests(&self) -> Vec<Vec<u8>> {
        self.requests.lock().expect("the requests").clone()
    }
}

fn serve(mut stream: TcpStream, reply: &Reply, seen: &Mutex<Vec<Vec<u8>>>) {
    let Some(request) = read_request(&mut stream) else {
        return;
    };
    seen.lock().expect("the requests").push(request.clone());
    match reply {
        Reply::Raw(bytes) => {
            let _ = stream.write_all(bytes);
        }
        Reply::Silent(time) => std::thread::sleep(*time),
        Reply::Forward(port) => {
            let Ok(mut service) = TcpStream::connect(("127.0.0.1", *port)) else {
                return;
            };
            // The copy to the service closes after its answer; the request
            // that the test checks is the one the tool sent.
            let end = find(&request, b"\r\n\r\n").expect("a head");
            let mut copy = request[..end + 2].to_vec();
            copy.extend_from_slice(b"Connection: close\r\n\r\n");
            copy.extend_from_slice(&request[end + 4..]);
            let _ = service.write_all(&copy);
            let mut answer = Vec::new();
            let _ = service.read_to_end(&mut answer);
            let _ = stream.write_all(&answer);
        }
    }
    let _ = stream.shutdown(Shutdown::Both);
}

fn find(bytes: &[u8], needle: &[u8]) -> Option<usize> {
    bytes
        .windows(needle.len())
        .position(|window| window == needle)
}

/// The head and the body (by its `Content-Length`) of one request.
fn read_request(stream: &mut TcpStream) -> Option<Vec<u8>> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let mut bytes = Vec::new();
    let mut buffer = [0_u8; 65536];
    loop {
        if let Some(end) = find(&bytes, b"\r\n\r\n") {
            let length = content_length(&bytes[..end]).unwrap_or(0);
            if bytes.len() >= end + 4 + length {
                return Some(bytes);
            }
        }
        let read = stream.read(&mut buffer).ok()?;
        if read == 0 {
            return (!bytes.is_empty()).then_some(bytes);
        }
        bytes.extend_from_slice(&buffer[..read]);
    }
}

fn content_length(head: &[u8]) -> Option<usize> {
    String::from_utf8_lossy(head)
        .split("\r\n")
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse().ok())
                .flatten()
        })
}

/// A request as its method and path, its headers in their order, and its
/// body.
pub struct Seen {
    pub line: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// Reads a recorded request.
pub fn seen(request: &[u8]) -> Seen {
    let end = find(request, b"\r\n\r\n").expect("a head");
    let head = String::from_utf8_lossy(&request[..end]).into_owned();
    let mut lines = head.split("\r\n");
    let line = lines.next().unwrap_or_default().to_owned();
    let headers = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.to_owned(), value.trim().to_owned()))
        .collect();
    Seen {
        line,
        headers,
        body: request[end + 4..].to_vec(),
    }
}

/// A port of `localhost` where nothing listens.
pub fn closed_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
    listener.local_addr().expect("an address").port()
}
