//! The general runner (16a, 10a): it starts one outside program, found on
//! the PATH, in a folder, with an empty standard input, the environment of
//! the person plus the variables of the call, and a time limit.
//!
//! Each call runs in its own process group. When the program stops, and at
//! the time limit, the runner kills the whole group, so that no program
//! that the call started stays. The runner reads both pipes in the thread
//! of the caller with `poll`: no thread waits for a pipe after `run`.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::process::{Pid, Signal, kill_process_group};

mod pipe;
mod running;

use pipe::Pipe;
pub use running::kill_children_and;
pub(crate) use running::running_groups;

/// The longest wait between two looks at a running program.
const LONGEST_WAIT: Duration = Duration::from_millis(20);
/// The first wait for the end of a program that closed its output. The
/// system closes the files of a program just before it says that it ended.
const FIRST_WAIT: Duration = Duration::from_micros(100);

/// One call of an outside program.
#[derive(Clone, Debug)]
pub struct Call {
    program: PathBuf,
    args: Vec<OsString>,
    folder: PathBuf,
    env: Vec<(OsString, OsString)>,
    /// True when the run starts from an empty environment, not from the
    /// environment of the person.
    clear: bool,
    /// The file whose bytes are the standard input; none: an empty input.
    input: Option<PathBuf>,
    limit: Duration,
}

/// A program that stopped in its time limit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finished {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    /// The exit code, or `None` when a signal stopped the program.
    pub code: Option<i32>,
}

impl Finished {
    /// True when the program exited with the code 0.
    #[must_use]
    pub fn success(&self) -> bool {
        self.code == Some(0)
    }
}

/// Why a call gave no output.
#[derive(Debug)]
pub enum CallError {
    /// The program did not stop, or a program that it started did not
    /// close its output, in the time limit. The runner killed the group.
    TimedOut,
    /// The system did not start the program, for example because the
    /// folder does not exist.
    Start(io::Error),
    /// The system failed while the program ran: to wait for it or to read
    /// its output. The runner killed the group.
    Running(io::Error),
}

impl fmt::Display for CallError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CallError::TimedOut => {
                formatter.write_str("the program did not stop in its time limit")
            }
            CallError::Start(error) => write!(formatter, "the program could not start: {error}"),
            CallError::Running(error) => write!(formatter, "the program could not run: {error}"),
        }
    }
}

impl std::error::Error for CallError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CallError::TimedOut => None,
            CallError::Start(error) | CallError::Running(error) => Some(error),
        }
    }
}

impl Call {
    /// A call of the program (a path, from `find_program`) in the folder,
    /// with no argument and the time limit.
    pub fn new(program: impl Into<PathBuf>, folder: impl Into<PathBuf>, limit: Duration) -> Self {
        Call {
            program: program.into(),
            args: Vec::new(),
            folder: folder.into(),
            env: Vec::new(),
            clear: false,
            input: None,
            limit,
        }
    }

    /// Gives the bytes of the file as the standard input of the program
    /// (for example the paths of `git checkout-index --stdin`, 13a). A
    /// file needs no thread that writes to a pipe.
    #[must_use]
    pub fn stdin_file(mut self, file: impl Into<PathBuf>) -> Self {
        self.input = Some(file.into());
        self
    }

    /// Adds the arguments, in their order.
    #[must_use]
    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.args
            .extend(args.into_iter().map(|arg| arg.as_ref().to_owned()));
        self
    }

    /// Sets an environment variable for the run, over the value of the
    /// person. An empty value sets the variable to the empty text.
    #[must_use]
    pub fn env(mut self, key: impl AsRef<OsStr>, value: impl AsRef<OsStr>) -> Self {
        self.env
            .push((key.as_ref().to_owned(), value.as_ref().to_owned()));
        self
    }

    /// Starts the run from an empty environment: the program gets only the
    /// variables that `env` sets. A caller that must control each variable
    /// (git, 10a) gives them all.
    #[must_use]
    pub fn env_clear(mut self) -> Self {
        self.clear = true;
        self
    }

    /// Runs the program, and gives its output when it stops and its group
    /// closes the output in the time limit. Else it kills the group and
    /// gives `TimedOut`. An exit code that is not 0 is not an error.
    ///
    /// # Errors
    ///
    /// See `CallError`.
    pub fn run(&self) -> Result<Finished, CallError> {
        let deadline = Instant::now() + self.limit;
        let input = match &self.input {
            Some(file) => Stdio::from(std::fs::File::open(file).map_err(CallError::Start)?),
            None => Stdio::null(),
        };
        let mut command = Command::new(&self.program);
        if self.clear {
            command.env_clear();
        }
        // The child and its record come under one hold of the lock, so that
        // `kill_children_and` sees each child that runs.
        let mut running = running_groups();
        let mut child = command
            .args(&self.args)
            .current_dir(&self.folder)
            .envs(self.env.iter().map(|(key, value)| (key, value)))
            .stdin(input)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn()
            .map_err(CallError::Start)?;
        let group = child.id();
        running.push(group);
        drop(running);
        let mut stdout = Pipe::new(child.stdout.take());
        let mut stderr = Pipe::new(child.stderr.take());
        let result = watch(&mut child, &mut stdout, &mut stderr, deadline);
        if result.is_err() {
            stop(&mut child);
        }
        running_groups().retain(|running| *running != group);
        let status = result?;
        Ok(Finished {
            stdout: stdout.into_bytes(),
            stderr: stderr.into_bytes(),
            code: status.code(),
        })
    }
}

/// Reads both pipes and waits for the program, until the program stopped
/// and both pipes are closed, or until the deadline.
fn watch(
    child: &mut Child,
    stdout: &mut Pipe,
    stderr: &mut Pipe,
    deadline: Instant,
) -> Result<ExitStatus, CallError> {
    let mut status = None;
    let mut wait = FIRST_WAIT;
    loop {
        if status.is_none() {
            status = child.try_wait().map_err(CallError::Running)?;
            if status.is_some() {
                // The leader stopped: kill each program that it started and
                // that keeps the pipes open. A small race stays: the leader
                // is already reaped, so when its group is empty, the system
                // can give its number to a new group before this kill. A
                // number is reused only after the whole range of numbers,
                // so this is very rare.
                kill_group(child);
            }
        }
        if let Some(status) = status
            && stdout.is_closed()
            && stderr.is_closed()
        {
            return Ok(status);
        }
        let now = Instant::now();
        if now >= deadline {
            return Err(CallError::TimedOut);
        }
        let left = deadline - now;
        if stdout.is_closed() && stderr.is_closed() {
            // No pipe can wake us: short looks first, then longer ones.
            std::thread::sleep(left.min(wait));
            wait = longer(wait);
        } else {
            wait_for_output(stdout, stderr, left.min(LONGEST_WAIT)).map_err(CallError::Running)?;
        }
    }
}

/// The next wait: a program that lives on with no output costs few looks.
fn longer(wait: Duration) -> Duration {
    (wait * 2).min(LONGEST_WAIT)
}

/// Waits until a pipe has bytes or is closed, at most for the time, and
/// reads each pipe that is ready.
fn wait_for_output(stdout: &mut Pipe, stderr: &mut Pipe, time: Duration) -> io::Result<()> {
    let timeout = Timespec {
        tv_sec: 0,
        tv_nsec: i64::from(time.subsec_nanos()),
    };
    let ready = {
        let mut fds: Vec<PollFd<'_>> = [&*stdout, &*stderr]
            .into_iter()
            .filter_map(Pipe::fd)
            .map(|fd| PollFd::from_borrowed_fd(fd, PollFlags::IN))
            .collect();
        match poll(&mut fds, Some(&timeout)) {
            Ok(_) | Err(rustix::io::Errno::INTR) => {}
            Err(error) => return Err(error.into()),
        }
        fds.iter()
            .map(|fd| !fd.revents().is_empty())
            .collect::<Vec<bool>>()
    };
    let mut ready = ready.into_iter();
    for pipe in [stdout, stderr] {
        if pipe.fd().is_some() && ready.next() == Some(true) {
            pipe.read_once()?;
        }
    }
    Ok(())
}

/// Kills the group, then the leader, then reaps the leader. The group goes
/// first: while the leader is not reaped, its number cannot name another
/// group.
fn stop(child: &mut Child) {
    kill_group(child);
    // The program can have stopped in the meantime; then there is nothing
    // to stop, and nothing else to do.
    let _ = child.kill();
    let _ = child.wait();
}

fn kill_group(child: &Child) {
    // An empty group gives an error: nothing is left to kill.
    let _ = kill_process_group(Pid::from_child(child), Signal::KILL);
}

/// The first executable file with the name in the folders of the PATH.
/// A folder of the PATH that is empty or relative names the current
/// folder, which can be a folder of the repository; it is never searched.
/// A name with a `/` is never searched.
#[must_use]
pub fn find_program(name: &str, path: Option<&OsStr>) -> Option<PathBuf> {
    if name.is_empty() || name.contains('/') {
        return None;
    }
    absolute_folders(path?)
        .into_iter()
        .map(|folder| folder.join(name))
        .find(|candidate| is_executable(candidate))
}

/// The absolute folders of a PATH, in their order.
#[must_use]
pub fn absolute_folders(path: &OsStr) -> Vec<PathBuf> {
    std::env::split_paths(path)
        .filter(|folder| folder.is_absolute())
        .collect()
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

#[cfg(test)]
mod tests;
