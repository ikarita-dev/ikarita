//! The server with no terminal that runs for a repository (23c): its port and
//! its key are in one file beside the page in the cache folder, which only
//! this user can read. The next `open` of the repository stops it with them.
//! An old file does no harm: the tool never stops a process by its number, and
//! a program that is not this server gets a request with a key of no use.

use std::fs;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ikarita_model::NAME;

use super::page_file::write_private;
use crate::serve::bind;
use crate::serve::routes::stop_path;

/// The longest wait for the answer of the old server.
const WAIT: Duration = Duration::from_secs(1);
/// The longest wait until it closed its port: longer than the time that it
/// gives to its last answers (`serve::signs`).
const CLOSES: Duration = Duration::from_secs(2);
/// Short: between the end of the old server and the next try, another
/// program can take the port.
const STEP: Duration = Duration::from_millis(2);

/// The file with the port and the key of the server of one repository.
pub struct Running(PathBuf);

impl Running {
    /// The file beside the page with this name.
    #[must_use]
    pub fn beside(pages: &Path, page: &str) -> Self {
        Self(pages.join(page).with_extension("server"))
    }

    fn text(port: u16, key: &str) -> String {
        format!("{port}\n{key}\n")
    }

    /// The port and the key, when the file has the form that `keep` writes.
    fn read(&self) -> Option<(u16, String)> {
        let text = fs::read_to_string(&self.0).ok()?;
        let (port, key) = text.trim_end().split_once('\n')?;
        let is_key = key.len() == 64 && key.bytes().all(|byte| byte.is_ascii_hexdigit());
        is_key.then_some((port.parse().ok()?, key.to_owned()))
    }

    /// Stops the old server, then gives a listener: on its port when that is
    /// free now, so a page of before says that a new map is there. Else on
    /// the first free one of `ports`.
    ///
    /// # Errors
    ///
    /// The error of the system when no port is free.
    pub fn replace(&self, ports: RangeInclusive<u16>) -> io::Result<(TcpListener, u16)> {
        if let Some((port, key)) = self.read()
            && stop(port, &key).unwrap_or(false)
        {
            let asked = Instant::now();
            while asked.elapsed() < CLOSES {
                if let Ok(listener) = TcpListener::bind((Ipv4Addr::LOCALHOST, port)) {
                    return Ok((listener, port));
                }
                std::thread::sleep(STEP);
            }
        }
        bind(ports)
    }

    /// Keeps the port and the key. With no file, the next `open` starts one
    /// more server, and each one stops by itself.
    pub fn keep(&self, port: u16, key: &str) {
        let _ = write_private(&self.0, Self::text(port, key).as_bytes());
    }

    /// Deletes the file of this server, not the one of a newer server.
    pub fn forget(&self, key: &str) {
        if self.read().is_some_and(|(_, own)| own == key) {
            let _ = fs::remove_file(&self.0);
        }
    }
}

/// Asks the server on the port to stop. True when it says that it does.
fn stop(port: u16, key: &str) -> io::Result<bool> {
    let place = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream = TcpStream::connect_timeout(&place, WAIT)?;
    stream.set_read_timeout(Some(WAIT))?;
    stream.set_write_timeout(Some(WAIT))?;
    let request = format!(
        "POST {} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nX-{NAME}-Key: {key}\r\nContent-Length: 0\r\n\r\n",
        stop_path()
    );
    stream.write_all(request.as_bytes())?;
    let mut answer = [0u8; 12];
    stream.read_exact(&mut answer)?;
    Ok(&answer == b"HTTP/1.1 204")
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::{Ipv4Addr, TcpListener, TcpStream};

    use super::{Running, stop};

    const KEY: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

    fn file(name: &str, text: &str) -> Running {
        let folder = std::env::temp_dir().join(format!("running-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let running = Running::beside(&folder, "shop-00.html");
        std::fs::write(&running.0, text).expect("a file");
        running
    }

    /// Wakes the program also when the test fails: else the scope waits for
    /// ever for its `accept`, and the message of the failure never comes.
    struct Wakes(u16);

    impl Drop for Wakes {
        fn drop(&mut self) {
            let _ = TcpStream::connect((Ipv4Addr::LOCALHOST, self.0));
        }
    }

    #[test]
    fn another_program_on_the_port_stays_and_a_free_port_is_taken() {
        let other = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a port");
        let port = other.local_addr().expect("an address").port();
        let running = file("other", &Running::text(port, KEY));
        std::thread::scope(|scope| {
            let program = scope.spawn(|| {
                let (mut stream, _) = other.accept().expect("a call");
                let mut start = [0u8; 4];
                stream.read_exact(&mut start).expect("a request");
                stream
                    .write_all(b"HTTP/1.1 404 Not Found\r\n\r\n")
                    .expect("an answer");
                start
            });
            let wakes = Wakes(port);
            let (_listener, own) = running.replace(0..=0).expect("a listener");
            assert_ne!(own, port);
            drop(wakes);
            assert_eq!(&program.join().expect("the program runs"), b"POST");
        });
    }

    #[test]
    fn a_file_of_a_dead_server_and_a_damaged_file_do_no_harm() {
        let free = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a port");
        let port = free.local_addr().expect("an address").port();
        drop(free);
        assert!(stop(port, KEY).is_err());
        assert!(
            file("dead", &Running::text(port, KEY))
                .replace(0..=0)
                .is_ok()
        );
        for text in ["", "4317", "x\ny\n", "4317\nshort\n", "99999\n"] {
            let running = file("damaged", text);
            assert!(running.read().is_none(), "{text}");
            assert!(running.replace(0..=0).is_ok());
        }
    }

    #[test]
    fn only_the_own_file_is_forgotten() {
        let running = file("own", "");
        running.keep(4317, KEY);
        running.forget(&KEY.replace('0', "1"));
        assert_eq!(running.read(), Some((4317, KEY.to_owned())));
        running.forget(KEY);
        assert!(!running.0.exists());
    }
}
