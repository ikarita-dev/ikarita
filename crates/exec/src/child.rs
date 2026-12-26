//! The parse child, on the side of the tool (03e, "The parse child"; D156,
//! D163): the tool starts itself as a child, sends it the requests of a
//! reader one at a time, and reads each reply, with a time limit. A child
//! that stops before its reply is started again one time for the same
//! request. A child that ends after its work is started again for the
//! next request, so that the system takes back its memory.

use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use ikarita_model::{NAME, ParseChannel, ParseStop, ReaderId};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
use rustix::process::{Pid, Signal, kill_process_group};

use crate::call::running_groups;

pub mod serve;

/// The version of the messages between the tool and its parse child.
pub const PROTOCOL: u32 = 1;

/// The argument that makes the tool a parse child; the second argument is
/// the identifier of the reader.
pub const CHILD_ARGUMENT: &str = "__parse-child";

/// The time of the first line of a new child.
const START: Duration = Duration::from_secs(60);

/// The longest wait of one `poll`.
const STEP: Duration = Duration::from_millis(500);

/// The first line of a child of this version of the tool.
#[must_use]
pub fn first_line(version: &str) -> String {
    format!("{NAME}-parse-child {PROTOCOL} {version}")
}

/// The name of the variable of the tests that makes a child stop (03e).
#[must_use]
pub fn test_variable() -> String {
    format!("{}_TEST_PARSE_CHILD", NAME.to_ascii_uppercase())
}

/// How the runner starts the parse children of one tree.
#[derive(Clone, Debug)]
pub struct ChildProgram {
    /// The executable of the tool.
    pub program: PathBuf,
    /// The version of the tool: the child must give the same.
    pub version: String,
    /// The value of the variable of the tests, when the tool has it.
    pub test: Option<OsString>,
}

/// The channel of one reader to its parse child.
pub struct ParseChild {
    program: ChildProgram,
    reader: ReaderId,
    folder: PathBuf,
    running: Option<Running>,
}

/// A child that runs.
struct Running {
    child: Child,
    input: File,
    output: File,
    /// The bytes read after the last full line.
    rest: Vec<u8>,
}

/// Why one exchange with a child gave no reply.
enum Lost {
    /// The child closed its output, or its input closed.
    Gone,
    TimedOut,
    Failed(io::Error),
}

impl ParseChild {
    /// The channel of the reader to children in the folder (the root of
    /// the tree). No child starts before the first request.
    #[must_use]
    pub fn new(program: ChildProgram, reader: ReaderId, folder: PathBuf) -> Self {
        ParseChild {
            program,
            reader,
            folder,
            running: None,
        }
    }

    /// Starts a child and reads its first line.
    fn start(&mut self) -> Result<&mut Running, ParseStop> {
        let failed = |message: String| ParseStop::Failed {
            message: format!("the parse child did not start: {message}"),
        };
        let mut command = Command::new(&self.program.program);
        command
            .arg(CHILD_ARGUMENT)
            .arg(self.reader.to_string())
            .current_dir(&self.folder)
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .process_group(0);
        if let Some(value) = &self.program.test {
            command.env(test_variable(), value);
        }
        // The child and its record come under one hold of the lock, so
        // that a signal kills each child that runs (03e).
        let mut groups = running_groups();
        let mut child = command.spawn().map_err(|error| failed(error.to_string()))?;
        groups.push(child.id());
        drop(groups);
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            stop(&mut child);
            return Err(failed("it has no pipes".to_owned()));
        };
        let mut running = Running {
            input: File::from(OwnedFd::from(input)),
            output: File::from(OwnedFd::from(output)),
            child,
            rest: Vec::new(),
        };
        let expected = first_line(&self.program.version);
        let line = running.line(Instant::now() + START);
        match line {
            Ok(line) if line == expected.as_bytes() => {}
            Ok(line) => {
                stop(&mut running.child);
                return Err(failed(format!(
                    "it gave \"{}\", not \"{expected}\"",
                    String::from_utf8_lossy(&line)
                )));
            }
            Err(_) => {
                stop(&mut running.child);
                return Err(failed("it gave no first line".to_owned()));
            }
        }
        Ok(self.running.insert(running))
    }

    /// Stops the child that runs, if one runs.
    fn end(&mut self) {
        if let Some(mut running) = self.running.take() {
            stop(&mut running.child);
        }
    }
}

impl ParseChannel for ParseChild {
    fn ask(&mut self, request: &[u8], limit: Duration) -> Result<Vec<u8>, ParseStop> {
        for _ in 0..2 {
            let running = match self.running.take() {
                Some(running) => self.running.insert(running),
                None => self.start()?,
            };
            match running.exchange(request, Instant::now() + limit) {
                Ok((reply, ends)) => {
                    if ends {
                        self.end();
                    }
                    return Ok(reply);
                }
                Err(Lost::Gone) => self.end(),
                Err(Lost::TimedOut) => {
                    self.end();
                    return Err(ParseStop::Stopped);
                }
                Err(Lost::Failed(error)) => {
                    self.end();
                    return Err(ParseStop::Failed {
                        message: format!("the parse child could not run: {error}"),
                    });
                }
            }
        }
        Err(ParseStop::Stopped)
    }
}

impl Drop for ParseChild {
    fn drop(&mut self) {
        self.end();
    }
}

impl Running {
    /// Sends the request and reads the reply: its bytes, and true when
    /// the child ends after it.
    fn exchange(&mut self, request: &[u8], deadline: Instant) -> Result<(Vec<u8>, bool), Lost> {
        let mut line = request.to_vec();
        line.push(b'\n');
        self.write(&line, deadline)?;
        let reply = self.line(deadline)?;
        match reply.split_first() {
            Some((b'+', rest)) => Ok((rest.to_vec(), false)),
            Some((b'.', rest)) => Ok((rest.to_vec(), true)),
            // A line of another form: the child is not a parse child of
            // this version, or it broke while it wrote.
            _ => Err(Lost::Gone),
        }
    }

    /// Writes all bytes to the input of the child, without a wait past
    /// the deadline.
    fn write(&mut self, mut bytes: &[u8], deadline: Instant) -> Result<(), Lost> {
        set_non_blocking(&self.input).map_err(Lost::Failed)?;
        while !bytes.is_empty() {
            wait(&self.input, PollFlags::OUT, deadline)?;
            match self.input.write(bytes) {
                Ok(0) => return Err(Lost::Gone),
                Ok(count) => bytes = bytes.get(count..).unwrap_or_default(),
                Err(error) if error.kind() == io::ErrorKind::BrokenPipe => {
                    return Err(Lost::Gone);
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                    ) => {}
                Err(error) => return Err(Lost::Failed(error)),
            }
        }
        Ok(())
    }

    /// Reads one full line from the output of the child, without its end.
    fn line(&mut self, deadline: Instant) -> Result<Vec<u8>, Lost> {
        // Each part that arrives is searched one time: a line can be long.
        let mut searched = 0;
        loop {
            let new = self.rest.get(searched..).unwrap_or_default();
            if let Some(end) = new.iter().position(|byte| *byte == b'\n') {
                let end = searched + end;
                let after = self.rest.split_off(end + 1);
                let mut line = std::mem::replace(&mut self.rest, after);
                line.pop();
                return Ok(line);
            }
            searched = self.rest.len();
            wait(&self.output, PollFlags::IN, deadline)?;
            let mut buffer = [0_u8; 64 * 1024];
            match self.output.read(&mut buffer) {
                Ok(0) => return Err(Lost::Gone),
                Ok(count) => self
                    .rest
                    .extend_from_slice(buffer.get(..count).unwrap_or_default()),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(Lost::Failed(error)),
            }
        }
    }
}

/// Waits until the pipe is ready for the flags, or closed, at most until
/// the deadline.
fn wait(pipe: &File, flags: PollFlags, deadline: Instant) -> Result<(), Lost> {
    loop {
        let now = Instant::now();
        if now >= deadline {
            return Err(Lost::TimedOut);
        }
        let time = (deadline - now).min(STEP);
        let timeout = Timespec {
            tv_sec: 0,
            tv_nsec: i64::from(time.subsec_nanos()),
        };
        let mut fds = [PollFd::new(pipe, flags)];
        match poll(&mut fds, Some(&timeout)) {
            Ok(_) | Err(rustix::io::Errno::INTR) => {}
            Err(error) => return Err(Lost::Failed(error.into())),
        }
        if fds.iter().any(|fd| !fd.revents().is_empty()) {
            return Ok(());
        }
    }
}

fn set_non_blocking(pipe: &File) -> io::Result<()> {
    let flags = fcntl_getfl(pipe)?;
    if !flags.contains(OFlags::NONBLOCK) {
        fcntl_setfl(pipe, flags | OFlags::NONBLOCK)?;
    }
    Ok(())
}

/// Kills the group of the child, then the child, reaps it, and removes
/// its record. The group goes first: while the child is not reaped, its
/// number cannot name another group.
fn stop(child: &mut Child) {
    let group = child.id();
    let _ = kill_process_group(Pid::from_child(child), Signal::KILL);
    let _ = child.kill();
    let _ = child.wait();
    running_groups().retain(|running| *running != group);
}

#[cfg(test)]
mod tests;
