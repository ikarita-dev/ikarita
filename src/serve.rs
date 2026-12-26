//! The local server of `open` (23b, 23c; D347 to
//! D350, D1021): only the standard library, `127.0.0.1` only, one thread for each
//! connection, the page as one complete file. It stops with
//! Ctrl+C, SIGTERM or SIGHUP, prints nothing more and exits 0; one with no
//! terminal also stops some time after the last page closed.

pub mod describe;
pub mod door;
pub mod http;
#[cfg(test)]
mod limits_tests;
pub mod read;
pub mod routes;
pub mod signs;
#[cfg(test)]
mod tests;

use std::io;
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};

use http::{read_request, send};
use routes::{Site, body_limit};

/// The first port (23b), then the next ones up to `LAST_PORT`, then a port
/// that the system gives.
pub const FIRST_PORT: u16 = 4317;
pub const LAST_PORT: u16 = 4326;

/// True while the server serves: a signal then stops the tool with exit
/// code 0 (23b), not `128 + n`.
static SERVING: AtomicBool = AtomicBool::new(false);

/// True while the server serves.
#[must_use]
pub fn serving() -> bool {
    SERVING.load(Ordering::SeqCst)
}

/// A listener on `127.0.0.1`: the first free port of `ports`, else a
/// port that the system gives.
///
/// # Errors
///
/// The error of the system when no port is free.
pub fn bind(ports: std::ops::RangeInclusive<u16>) -> io::Result<(TcpListener, u16)> {
    let listener = ports
        .filter_map(|port| TcpListener::bind((Ipv4Addr::LOCALHOST, port)).ok())
        .next()
        .map_or_else(|| TcpListener::bind((Ipv4Addr::LOCALHOST, 0)), Ok)?;
    let port = listener.local_addr()?.port();
    Ok((listener, port))
}

/// A new key: 32 random bytes of the system, as 64 hexadecimal digits.
///
/// # Errors
///
/// The error of the system random source.
pub fn new_key() -> io::Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|error| io::Error::other(error.to_string()))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Answers one connection: one request, one answer, then the connection
/// closes. A request that a limit refuses gets no answer.
pub fn handle(mut stream: TcpStream, site: &Site) {
    let timed = stream.try_clone();
    let request = match timed {
        Ok(timed) => read_request(
            &mut stream,
            |left| timed.set_read_timeout(Some(left)),
            body_limit,
        ),
        Err(_) => None,
    };
    match request {
        // A connection with no request is no sign of a page and has no answer
        // to wait for: a browser opens some that it never uses.
        Some(request) => site
            .signs
            .during(|| send(&mut stream, &site.answer(&request))),
        None => {
            let _ = stream.shutdown(std::net::Shutdown::Both);
        }
    }
}

/// Sets the state to serving, then calls `announce`: a signal after the
/// lines of `announce` (for example "Stop with Ctrl+C.") stops the tool
/// with exit code 0 (23b).
fn start(announce: impl FnOnce()) {
    SERVING.store(true, Ordering::SeqCst);
    announce();
}

/// Serves until a signal stops the tool. `announce` prints the lines for
/// the person; it runs only when the state is serving.
pub fn serve(listener: &TcpListener, site: &Site, announce: impl FnOnce()) -> ! {
    start(announce);
    accept(listener, site, &AtomicBool::new(false));
    unreachable!("nothing closes the listener")
}

/// A signal stops the tool with exit code 0 from now on.
pub fn is_serving_now() {
    SERVING.store(true, Ordering::SeqCst);
}

/// Answers each connection until `closed` is true; a last connection wakes
/// it up (`close`).
pub fn accept(listener: &TcpListener, site: &Site, closed: &AtomicBool) {
    // Safari opens a connection before it needs one. On one thread, the
    // page waited 10 seconds for it.
    std::thread::scope(|scope| {
        loop {
            let accepted = listener.accept();
            if closed.load(Ordering::SeqCst) {
                break;
            }
            if let Ok((stream, _)) = accepted {
                scope.spawn(|| handle(stream, site));
            }
        }
    });
}

/// Ends `accept` on this port.
pub fn close(port: u16, closed: &AtomicBool) {
    closed.store(true, Ordering::SeqCst);
    let _ = TcpStream::connect((Ipv4Addr::LOCALHOST, port));
}
