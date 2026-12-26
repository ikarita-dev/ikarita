//! The tests of the limits of a request and of the steps of the port of
//! the local server (23b, "Safety", rule 4; "The server").

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use super::http::read_request;
use super::tests::{folder, site};
use super::{bind, handle, new_key};

#[test]
fn the_limits_of_a_request() {
    let limit = |method: &str, path: &str| super::routes::body_limit(method, path);
    let read = |bytes: &[u8]| read_request(&mut &bytes[..], |_| Ok(()), limit);
    let good = read(b"POST /commit HTTP/1.1\r\nHost: a\r\nContent-Length: 2\r\n\r\n{}");
    assert_eq!(good.map(|request| request.body), Some(b"{}".to_vec()));
    let head = format!("GET / HTTP/1.1\r\nX-Long: {}\r\n\r\n", "a".repeat(8 * 1024));
    assert_eq!(read(head.as_bytes()), None);
    let big = format!(
        "POST /commit HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
        16 * 1024 + 1
    );
    assert_eq!(read(big.as_bytes()), None);
    assert!(
        read(
            format!(
                "POST /share HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
                3 * 1024 * 1024
            )
            .as_bytes()
        )
        .is_none()
    );
    assert_eq!(
        read(b"POST /commit HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n"),
        None
    );
    assert_eq!(read(b"GET / HTTP/1.1\r\nContent-Length: 2\r\n\r\nab"), None);
    assert_eq!(read(b"GET / HTTP/2\r\n\r\n"), None);
    assert_eq!(
        read(b"POST /commit HTTP/1.1\r\nContent-Length: 5\r\n\r\n{}"),
        None
    );
}

#[test]
fn the_port_steps_when_the_first_is_busy() {
    let busy = TcpListener::bind((Ipv4Addr::LOCALHOST, 4600)).expect("bind");
    let (next, port) = bind(4600..=4601).expect("bind");
    assert_eq!(port, 4601);
    let (_other, port) = bind(4600..=4601).expect("bind");
    assert!(port != 4600 && port != 4601 && port != 0);
    drop((busy, next));
    assert_eq!(new_key().expect("key").len(), 64);
    assert_ne!(new_key().expect("key"), new_key().expect("key"));
}

/// The lines that tell the person to stop with Ctrl+C come only when the
/// state is serving: a signal right after them stops the tool with exit
/// code 0 (23b), not `128 + n`.
#[test]
fn the_state_is_serving_before_the_lines() {
    let mut seen = None;
    super::start(|| seen = Some(super::serving()));
    assert_eq!(seen, Some(true));
}

#[test]
fn a_slow_request_is_closed_and_a_real_one_is_answered() {
    let (listener, port) = bind(4500..=4500).expect("bind");
    let mut site = site(folder("socket"));
    site.port = port;
    let page = site.door.path();
    let site = Arc::new(site);
    let served = Arc::clone(&site);
    let thread = std::thread::spawn(move || {
        for _ in 0..2 {
            let (stream, _) = listener.accept().expect("accept");
            handle(stream, &served);
        }
    });
    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).expect("connect");
    write!(
        stream,
        "GET {page} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"
    )
    .expect("write");
    let mut text = String::new();
    stream.read_to_string(&mut text).expect("read");
    assert!(text.starts_with("HTTP/1.1 200 OK\r\n"), "{text}");
    assert!(text.contains("\r\n\r\n<!doctype html>"));
    // A head that never ends: the server closes it after its time.
    let mut slow = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).expect("connect");
    slow.set_read_timeout(Some(Duration::from_secs(20)))
        .expect("time");
    write!(slow, "GET / HTTP/1.1\r\n").expect("write");
    let start = std::time::Instant::now();
    let mut rest = Vec::new();
    let _ = slow.read_to_end(&mut rest);
    assert!(rest.is_empty());
    assert!(start.elapsed() < Duration::from_secs(15));
    thread.join().expect("the server");
}
