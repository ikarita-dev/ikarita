//! The parse child (03e, "The parse child"; D156, D163): a reader sends
//! the work of its parse as requests, and gets the replies. The runner of
//! the tool sends them to a child process, the tool itself; with no
//! runner of a child (a library caller, the tests of a crate), the reader
//! serves its own requests in its process, with the same code.

use std::time::Duration;

/// The most tokens that one parse child parses before it ends (03e): the
/// child ends after the reply in which its count reaches this number, so
/// that the system takes its memory back.
pub const CHILD_WORK: usize = 1_000_000;

/// The time of a request for each file in it (03e).
pub const SECONDS_FOR_EACH_FILE: u64 = 60;

/// The time limit of a request with this number of files (at least one).
#[must_use]
pub fn time_limit(files: usize) -> Duration {
    let files = u64::try_from(files.max(1)).unwrap_or(u64::MAX);
    Duration::from_secs(SECONDS_FOR_EACH_FILE.saturating_mul(files))
}

/// The channel of a reader to its parse child, for one run of the reader.
pub trait ParseChannel: Send {
    /// Sends one request (one line of JSON, with no line break) and gives
    /// the reply of the child.
    ///
    /// # Errors
    ///
    /// See `ParseStop`.
    fn ask(&mut self, request: &[u8], limit: Duration) -> Result<Vec<u8>, ParseStop>;

    /// Asks for all the units, and gives the reply of each with its place in
    /// the list, one time, in any order. The reader knows its files before it
    /// asks, so the channel can choose how to get the replies (D1100).
    fn ask_all(&mut self, units: &[ParseUnit], give: &Give) {
        for (at, unit) in units.iter().enumerate() {
            give(at, self.ask(&unit.request, time_limit(unit.files)));
        }
    }
}

/// Takes the reply of the unit at a place of the list, on any thread, so
/// that the values of the replies are made on more than one core too.
pub type Give<'g> = dyn Fn(usize, Result<Vec<u8>, ParseStop>) + Sync + 'g;

/// One request whose reply depends only on its own bytes and on the files
/// that it names, never on another request: one file, or one package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseUnit {
    /// One line of JSON, with no line break.
    pub request: Vec<u8>,
    /// The file, from the root of the tree, when the reply depends only on
    /// the request and on the bytes of this one file: then the tool can keep
    /// the reply for another run.
    pub path: Option<String>,
    /// How many files it parses, for its time limit.
    pub files: usize,
    /// The bytes of these files, as a measure of the work; 0 when they are
    /// not known.
    pub bytes: u64,
}

/// Why a request has no reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseStop {
    /// The child stopped before its reply two times (a crash, a stack
    /// overflow, the memory limit), or one time at its time limit. The
    /// reader counts the files of the request as files that a limit
    /// refuses (D163); the map goes on.
    Stopped,
    /// A defect or a failure of the system: the child cannot start, its
    /// first line is wrong, or a pipe fails. The tool stops with an
    /// internal error.
    Failed { message: String },
}

/// The side of a reader in the parse child: it serves the requests of
/// the reader, one at a time.
pub trait ParseServer: Send {
    /// The size of the stack of the thread that serves the requests.
    fn stack(&self) -> usize;
    /// Serves one request.
    fn serve(&mut self, request: &[u8]) -> Served;
}

/// The reply to one request, and the work that it took.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Served {
    /// One line of JSON, with no line break.
    pub reply: Vec<u8>,
    /// The bytes of the file, when the reply depends only on the request and
    /// on them; none for a failure and for a file that is not read whole.
    pub source: Option<Vec<u8>>,
    /// The tokens of the files that the request parsed (03e).
    pub work: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_limit_grows_with_the_files() {
        assert_eq!(time_limit(0), Duration::from_secs(60));
        assert_eq!(time_limit(1), Duration::from_secs(60));
        assert_eq!(time_limit(3), Duration::from_secs(180));
        assert_eq!(time_limit(usize::MAX), Duration::from_secs(u64::MAX));
    }
}
