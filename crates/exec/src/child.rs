//! The parse child, on the side of the tool (03e, "The parse child"; D156,
//! D163): the tool starts itself as a child, sends it the requests of a
//! reader ahead of the replies, and reads each reply, with a time limit. A
//! child that stops before a reply is started again one time for the same
//! request. A child that ends after its work is started again for the
//! next request, so that the system takes back its memory.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::fs::File;
use std::iter::Peekable;
use std::os::fd::OwnedFd;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use ikarita_model::{NAME, ParseStop, ParseUnit, ReaderId, time_limit};
use rustix::process::{Pid, Signal, kill_process_group, setpriority_process};

use crate::call::running_groups;

pub mod kept;
mod pipe;
mod pool;
pub mod serve;

use kept::Source;
pub use pool::ParseChildren;
pub(crate) use pool::use_half;

/// The version of the messages between the tool and its parse child.
pub const PROTOCOL: u32 = 2;

/// The argument that makes the tool a parse child; the second argument is
/// the identifier of the reader.
pub const CHILD_ARGUMENT: &str = "__parse-child";

/// The time of the first line of a new child.
const START: Duration = Duration::from_secs(60);

/// The most requests that wait at a child, with the one that it serves: it
/// never waits for the tool, also with many small files (D1100).
const AHEAD: usize = 64;

/// The most bytes of the files of these requests, when they are more than
/// one: a child that ends leaves little work to send again.
const AHEAD_BYTES: u64 = 64_000;

/// The priority of a child that the tool adds to the first one: the program
/// that the person uses now comes first.
const LOW: i32 = 10;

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

/// One place for a child of a reader: at most one child runs in it.
struct ParseChild {
    program: ChildProgram,
    reader: ReaderId,
    folder: PathBuf,
    /// The system gives its time to other programs first.
    low: bool,
    running: Option<Running>,
}

/// A child that runs.
struct Running {
    child: Child,
    input: File,
    output: File,
    /// The bytes read after the last full line.
    rest: Vec<u8>,
    /// So many of them have no end of a line.
    searched: usize,
}

/// The reply of a child, and the hash of the file that it read.
struct Answer {
    reply: Vec<u8>,
    source: Option<Source>,
}

/// Takes the answer to each request, by the number of its unit.
type Take<'t> = dyn Fn(usize, Result<Answer, ParseStop>) + Sync + 't;

/// Why one exchange with a child gave no reply.
enum Lost {
    /// The child closed its output, or its input closed.
    Gone,
    TimedOut,
    Failed(ParseStop),
}

/// How an exchange with a child ends, with no fault.
enum Ends {
    /// Each request has its reply.
    AllDone,
    /// The child ends after its work; a request that it did not read waits.
    Child,
}

/// One request, by the number of its unit.
struct Work<'u> {
    at: usize,
    request: &'u [u8],
    limit: Duration,
    bytes: u64,
}

impl<'u> Work<'u> {
    fn of((at, unit): (usize, &'u ParseUnit)) -> Self {
        Work {
            at,
            request: &unit.request,
            limit: time_limit(unit.files),
            bytes: unit.bytes,
        }
    }
}

/// Takes more work while the child has less than it can have.
fn fill<'u>(
    waiting: &mut VecDeque<Work<'u>>,
    next: &mut Peekable<&mut dyn Iterator<Item = Work<'u>>>,
) {
    let mut bytes: u64 = waiting.iter().map(|work| work.bytes).sum();
    while waiting.len() < AHEAD {
        let fits = |work: &Work| waiting.is_empty() || bytes + work.bytes <= AHEAD_BYTES;
        let Some(work) = next.next_if(fits) else {
            return;
        };
        bytes += work.bytes;
        waiting.push_back(work);
    }
}

impl ParseChild {
    /// Children of the reader in the folder (the root of the tree). No child
    /// starts before the first request.
    fn new(program: ChildProgram, reader: ReaderId, folder: PathBuf, low: bool) -> Self {
        ParseChild {
            program,
            reader,
            folder,
            low,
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
        if self.low {
            // With no right to do it, the child has the usual priority.
            let _ = setpriority_process(Some(Pid::from_child(&child)), LOW);
        }
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            stop(&mut child);
            return Err(failed("it has no pipes".to_owned()));
        };
        let mut running = Running {
            input: File::from(OwnedFd::from(input)),
            output: File::from(OwnedFd::from(output)),
            child,
            rest: Vec::new(),
            searched: 0,
        };
        let expected = first_line(&self.program.version);
        let line = running.first_line(Instant::now() + START);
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

impl ParseChild {
    /// Sends the work and gives each reply. The child serves in the order of
    /// the requests, so the first one with no reply is the one that stops it.
    ///
    /// # Errors
    ///
    /// When no child can run: the reason, and the work that this call took
    /// and that has no reply.
    fn serve<'u>(
        &mut self,
        next: &mut dyn Iterator<Item = Work<'u>>,
        give: &Take,
    ) -> Result<(), (ParseStop, Vec<Work<'u>>)> {
        let mut next = next.peekable();
        let mut waiting: VecDeque<Work> = VecDeque::new();
        // The first of `waiting` stopped a child one time.
        let mut again = false;
        loop {
            fill(&mut waiting, &mut next);
            let Some(first) = waiting.front().map(|work| work.at) else {
                return Ok(());
            };
            let running = match self.running.take() {
                Some(running) => Ok(self.running.insert(running)),
                None => self.start(),
            };
            let end = match running {
                Ok(running) => running.exchange(&mut waiting, &mut next, give),
                Err(stop) => Err(Lost::Failed(stop)),
            };
            if matches!(end, Ok(Ends::AllDone)) {
                return Ok(());
            }
            self.end();
            let same = waiting.front().is_some_and(|work| work.at == first);
            match end {
                Ok(_) => again = false,
                Err(Lost::Gone) if !(again && same) => again = true,
                Err(Lost::Gone | Lost::TimedOut) => {
                    again = false;
                    if let Some(work) = waiting.pop_front() {
                        give(work.at, Err(ParseStop::Stopped));
                    }
                }
                // A defect or the system: nothing more goes to this child.
                Err(Lost::Failed(stop)) => {
                    waiting.extend(next.next());
                    return Err((stop, waiting.into()));
                }
            }
        }
    }
}

impl Drop for ParseChild {
    fn drop(&mut self) {
        self.end();
    }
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
