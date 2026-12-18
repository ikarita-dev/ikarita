//! The tests of the limits of a request and of the steps of the port of
//! the local server (23b, "Safety", rule 4; "The server").

use std::net::{Ipv4Addr, TcpListener};

use super::http::read_request;
use super::{bind, new_key};

#[test]
fn the_limits_of_a_request() {
    let limit = |method: &str, path: &str| super::routes::body_limit(method, path);
    let read = |bytes: &[u8]| read_request(&mut &bytes[..], |_| Ok(()), limit);
    let good = read(b"POST /template HTTP/1.1\r\nHost: a\r\nContent-Length: 2\r\n\r\n{}");
    assert_eq!(good.map(|request| request.body), Some(b"{}".to_vec()));
    let head = format!("GET / HTTP/1.1\r\nX-Long: {}\r\n\r\n", "a".repeat(8 * 1024));
    assert_eq!(read(head.as_bytes()), None);
    let big = format!(
        "POST /template HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
        4 * 1024 + 1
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
        read(b"POST /template HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n"),
        None
    );
    assert_eq!(read(b"GET / HTTP/1.1\r\nContent-Length: 2\r\n\r\nab"), None);
    assert_eq!(read(b"GET / HTTP/2\r\n\r\n"), None);
    assert_eq!(
        read(b"POST /template HTTP/1.1\r\nContent-Length: 5\r\n\r\n{}"),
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
