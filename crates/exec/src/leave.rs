//! A run of the tool that continues after the command returns (23c): the
//! command starts the tool again and waits; the second run prints the
//! result, leaves the terminal and the streams of the command, and says so.
//! The two talk through one pair of sockets, the standard input of the
//! second run: when one of them ends, the other one knows it.

use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::fs::FileTypeExt;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command, Stdio};

/// Starts the program with the streams of this process, and waits until it
/// ends or leaves. Gives its exit code; `None` when it left and continues.
/// The program gets exactly the variables of `env`.
///
/// # Errors
///
/// The error of the system when the program does not start.
pub fn start_and_wait(
    program: &Path,
    args: &[OsString],
    folder: &Path,
    env: &[(OsString, OsString)],
) -> io::Result<Option<i32>> {
    let (mut here, there) = UnixStream::pair()?;
    let mut child = Command::new(program)
        .args(args)
        .current_dir(folder)
        .env_clear()
        .envs(env.iter().map(|(key, value)| (key, value)))
        .stdin(Stdio::from(OwnedFd::from(there)))
        .spawn()?;
    if here.read_exact(&mut [0u8; 1]).is_ok() {
        return Ok(None);
    }
    // A signal gives no code: the run failed.
    Ok(Some(child.wait()?.code().unwrap_or(2)))
}

/// The command that waits for this run.
#[derive(Debug)]
pub struct Waiting(UnixStream);

impl Waiting {
    /// The command that started this run with `start_and_wait`: the
    /// standard input is a socket. `None` for each other run.
    #[must_use]
    pub fn of_input() -> Option<Self> {
        let input = io::stdin().as_fd().try_clone_to_owned().ok()?;
        let file = File::from(input);
        let socket = file
            .metadata()
            .is_ok_and(|meta| meta.file_type().is_socket());
        socket.then(|| Self(UnixStream::from(OwnedFd::from(file))))
    }

    /// False when the command ended, for example with Ctrl+C.
    #[must_use]
    pub fn is_there(&self) -> bool {
        let looked = self.0.set_nonblocking(true).and_then(|()| {
            let read = (&self.0).read(&mut [0u8; 1]);
            self.0.set_nonblocking(false)?;
            read
        });
        // The command never writes: the end of the stream is its end.
        !matches!(looked, Ok(0))
    }

    /// Leaves the command: a session of its own, so the end of the terminal
    /// does not stop this run; no stream of the command, so nobody waits for
    /// them; then the word to the command, which returns. False when the
    /// command is not there any more.
    #[must_use]
    pub fn leave(mut self) -> bool {
        // The leader of a group cannot do it, and then has a group already.
        let _ = rustix::process::setsid();
        let nowhere = File::options().read(true).write(true).open("/dev/null");
        let Ok(nowhere) = nowhere else {
            return false;
        };
        let closed = rustix::stdio::dup2_stdin(&nowhere)
            .and_then(|()| rustix::stdio::dup2_stdout(&nowhere))
            .and_then(|()| rustix::stdio::dup2_stderr(&nowhere));
        closed.is_ok() && self.0.write_all(&[1]).is_ok()
    }
}
