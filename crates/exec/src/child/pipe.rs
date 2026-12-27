//! The two pipes of a parse child (03e, "The messages"): the tool writes the
//! next requests while the child works, so the child never waits, and neither
//! side waits for the other with a full pipe.

use std::collections::VecDeque;
use std::fs::File;
use std::io::{self, Read, Write};
use std::iter::Peekable;
use std::time::{Duration, Instant};

use ikarita_model::ParseStop;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};

use super::{Answer, Ends, Lost, Running, Take, Work, fill};

/// The longest wait of one `poll`.
const STEP: Duration = Duration::from_millis(500);

impl From<io::Error> for Lost {
    fn from(error: io::Error) -> Self {
        Lost::Failed(ParseStop::Failed {
            message: format!("the parse child could not run: {error}"),
        })
    }
}

impl Running {
    /// Sends the requests that wait, takes more of them as the replies come,
    /// and gives each reply. The time of a request starts when the child
    /// finished the one before.
    pub(super) fn exchange<'u>(
        &mut self,
        waiting: &mut VecDeque<Work<'u>>,
        next: &mut Peekable<&mut dyn Iterator<Item = Work<'u>>>,
        give: &Take,
    ) -> Result<Ends, Lost> {
        set_non_blocking(&self.input)?;
        let mut out = Vec::new();
        waiting.iter().for_each(|work| add(&mut out, work));
        let mut written = 0;
        // A child that ends can close its input before the tool read its
        // last reply.
        let mut closed = false;
        let mut started = Instant::now();
        while let Some(first) = waiting.front() {
            if let Some(line) = self.full_line() {
                let Some((mark, reply)) = line.split_first() else {
                    return Err(Lost::Gone);
                };
                // A line of another form: the child is not a parse child of
                // this version, or it broke while it wrote.
                if !matches!(mark, b'+' | b'.') {
                    return Err(Lost::Gone);
                }
                give(first.at, Ok(answer(reply)));
                waiting.pop_front();
                started = Instant::now();
                if *mark == b'.' {
                    return Ok(Ends::Child);
                }
                let sent = waiting.len();
                fill(waiting, next);
                if waiting.len() > sent {
                    out.drain(..written);
                    written = 0;
                    waiting.range(sent..).for_each(|work| add(&mut out, work));
                }
                continue;
            }
            let deadline = started + first.limit;
            let writes = written < out.len() && !closed;
            let (can_write, can_read) = self.wait(writes, deadline)?;
            if can_write {
                match self.input.write(&out[written..]) {
                    Ok(count) => written += count,
                    Err(error) if is_later(&error) => {}
                    Err(error) if error.kind() == io::ErrorKind::BrokenPipe => closed = true,
                    Err(error) => return Err(error.into()),
                }
            }
            if can_read {
                self.read_some()?;
            }
        }
        Ok(Ends::AllDone)
    }

    /// Reads the first line of the child, without its end.
    pub(super) fn first_line(&mut self, deadline: Instant) -> Result<Vec<u8>, Lost> {
        loop {
            if let Some(line) = self.full_line() {
                return Ok(line);
            }
            self.wait(false, deadline)?;
            self.read_some()?;
        }
    }

    /// The next full line that the tool has, without its end.
    fn full_line(&mut self) -> Option<Vec<u8>> {
        // Each part that arrives is searched one time: a line can be long.
        let new = self.rest.get(self.searched..).unwrap_or_default();
        let Some(end) = new.iter().position(|byte| *byte == b'\n') else {
            self.searched = self.rest.len();
            return None;
        };
        let after = self.rest.split_off(self.searched + end + 1);
        let mut line = std::mem::replace(&mut self.rest, after);
        line.pop();
        self.searched = 0;
        Some(line)
    }

    fn read_some(&mut self) -> Result<(), Lost> {
        let mut buffer = [0_u8; 64 * 1024];
        match self.output.read(&mut buffer) {
            Ok(0) => Err(Lost::Gone),
            Ok(count) => {
                self.rest
                    .extend_from_slice(buffer.get(..count).unwrap_or_default());
                Ok(())
            }
            Err(error) if is_later(&error) => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    /// Waits until the child reads, when the tool has something to write, or
    /// until it wrote or closed its output, at most until the deadline.
    fn wait(&self, writes: bool, deadline: Instant) -> Result<(bool, bool), Lost> {
        loop {
            let now = Instant::now();
            if now >= deadline {
                return Err(Lost::TimedOut);
            }
            let timeout = Timespec {
                tv_sec: 0,
                tv_nsec: i64::from((deadline - now).min(STEP).subsec_nanos()),
            };
            let output = PollFd::new(&self.output, PollFlags::IN);
            let mut fds = vec![output];
            if writes {
                fds.push(PollFd::new(&self.input, PollFlags::OUT));
            }
            match poll(&mut fds, Some(&timeout)) {
                Ok(_) | Err(rustix::io::Errno::INTR) => {}
                Err(error) => return Err(io::Error::from(error).into()),
            }
            let ready = |at: usize| fds.get(at).is_some_and(|fd| !fd.revents().is_empty());
            if ready(0) || ready(1) {
                return Ok((ready(1), ready(0)));
            }
        }
    }
}

/// The parts of a reply line after its mark: `#`, the hash of the file and a
/// space, when the child gives it, then the reply.
fn answer(line: &[u8]) -> Answer {
    let source = line.strip_prefix(b"#").and_then(|line| {
        let (digits, rest) = line.split_first_chunk::<64>()?;
        let mut source = [0; 32];
        for (byte, pair) in source.iter_mut().zip(digits.chunks(2)) {
            *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
        }
        Some((source, rest.strip_prefix(b" ")?))
    });
    Answer {
        reply: source.map_or(line, |(_, reply)| reply).to_vec(),
        source: source.map(|(source, _)| source),
    }
}

fn add(out: &mut Vec<u8>, work: &Work) {
    out.extend_from_slice(work.request);
    out.push(b'\n');
}

fn is_later(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
    )
}

fn set_non_blocking(pipe: &File) -> io::Result<()> {
    let flags = fcntl_getfl(pipe)?;
    if !flags.contains(OFlags::NONBLOCK) {
        fcntl_setfl(pipe, flags | OFlags::NONBLOCK)?;
    }
    Ok(())
}
