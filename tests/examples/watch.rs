//! A guard against a run that does not end: it says which one, and stops the
//! tests.

use std::io::Write;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

/// Far more than a run needs on a slow computer: each one takes less than two
/// seconds in a debug build.
const LIMIT: Duration = Duration::from_secs(90);

/// Does the work. When it does not end, the program of the tests stops: a
/// thread that works cannot be stopped alone.
pub fn ends<T>(name: &str, work: impl FnOnce() -> T) -> T {
    let (done, wait) = channel::<()>();
    let name = name.to_owned();
    let guard = std::thread::spawn(move || {
        if wait.recv_timeout(LIMIT) == Err(RecvTimeoutError::Timeout) {
            // Not `eprintln!`: the tests keep its text to themselves.
            let text = format!("{name}: no map after {} seconds\n", LIMIT.as_secs());
            let _ = std::io::stderr().write_all(text.as_bytes());
            std::process::exit(101);
        }
    });
    let value = work();
    drop(done);
    guard.join().expect("the guard ends");
    value
}
