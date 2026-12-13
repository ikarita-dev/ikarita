//! The general runner (16a, 10a): it starts one outside program, found on
//! the PATH, in a folder, with an empty standard input, the environment of
//! the person plus the variables of the call, and a time limit.

use std::ffi::{OsStr, OsString};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// The first and the longest wait between two looks at a running program.
const FIRST_WAIT: Duration = Duration::from_millis(1);
const LONGEST_WAIT: Duration = Duration::from_millis(20);

/// One call of an outside program.
#[derive(Clone, Debug)]
pub struct Call {
    program: PathBuf,
    args: Vec<OsString>,
    folder: PathBuf,
    env: Vec<(OsString, OsString)>,
    limit: Duration,
}

/// A program that stopped in its time limit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finished {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    /// True when the program exited with the code 0.
    pub success: bool,
    /// The exit code, or `None` when a signal stopped the program.
    pub code: Option<i32>,
}

/// Why a call gave no output.
#[derive(Debug)]
pub enum CallError {
    /// The program, or a program that it started, did not stop or did not
    /// close its output in the time limit. The runner stopped the program.
    TimedOut,
    /// The system did not start the program, for example because the
    /// folder does not exist.
    Start(io::Error),
    /// The system failed while the program ran: to wait for it or to read
    /// its output.
    Running(io::Error),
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
            limit,
        }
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

    /// Runs the program, and gives its output when it stops and closes its
    /// output in the time limit. Else it stops the program and gives
    /// `TimedOut`. An exit code that is not 0 is not an error.
    ///
    /// # Errors
    ///
    /// See `CallError`.
    pub fn run(&self) -> Result<Finished, CallError> {
        let deadline = Instant::now() + self.limit;
        let mut child = Command::new(&self.program)
            .args(&self.args)
            .current_dir(&self.folder)
            .envs(self.env.iter().map(|(key, value)| (key, value)))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(CallError::Start)?;
        let readers = read_output(&mut child);
        let (stdout, stderr) = match readers {
            Ok(readers) => readers,
            Err(error) => {
                stop(&mut child);
                return Err(CallError::Running(error));
            }
        };
        let status = wait(&mut child, deadline)?;
        let stdout = receive(&stdout, deadline)?;
        let stderr = receive(&stderr, deadline)?;
        Ok(Finished {
            stdout,
            stderr,
            success: status.success(),
            code: status.code(),
        })
    }
}

type Output = Receiver<io::Result<Vec<u8>>>;

/// Reads the standard output and the standard error in two threads, so
/// that a program that fills one pipe does not wait for the other.
fn read_output(child: &mut Child) -> io::Result<(Output, Output)> {
    let stdout = read_in_thread(child.stdout.take())?;
    let stderr = read_in_thread(child.stderr.take())?;
    Ok((stdout, stderr))
}

fn read_in_thread(pipe: Option<impl Read + Send + 'static>) -> io::Result<Output> {
    let (sender, receiver) = mpsc::channel();
    std::thread::Builder::new().spawn(move || {
        let mut bytes = Vec::new();
        let result = match pipe {
            Some(mut pipe) => pipe.read_to_end(&mut bytes).map(|_| bytes),
            None => Ok(bytes),
        };
        // The receiver is gone after a time-out; then nobody needs it.
        let _ = sender.send(result);
    })?;
    Ok(receiver)
}

/// Waits for the program until the deadline, and stops it after.
fn wait(child: &mut Child, deadline: Instant) -> Result<ExitStatus, CallError> {
    let mut pause = FIRST_WAIT;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {
                let now = Instant::now();
                if now >= deadline {
                    stop(child);
                    return Err(CallError::TimedOut);
                }
                std::thread::sleep(pause.min(deadline - now));
                pause = (pause * 2).min(LONGEST_WAIT);
            }
            Err(error) => {
                stop(child);
                return Err(CallError::Running(error));
            }
        }
    }
}

/// The output of one pipe. A program that started another program can
/// exit while the other program keeps the pipe open; the deadline holds
/// for that case too.
fn receive(output: &Output, deadline: Instant) -> Result<Vec<u8>, CallError> {
    let left = deadline.saturating_duration_since(Instant::now());
    match output.recv_timeout(left) {
        Ok(Ok(bytes)) => Ok(bytes),
        Ok(Err(error)) => Err(CallError::Running(error)),
        Err(RecvTimeoutError::Timeout) => Err(CallError::TimedOut),
        Err(RecvTimeoutError::Disconnected) => Err(CallError::Running(io::Error::other(
            "the output of the program was not read",
        ))),
    }
}

fn stop(child: &mut Child) {
    // The program can have stopped in the meantime; then there is nothing
    // to stop, and nothing else to do.
    let _ = child.kill();
    let _ = child.wait();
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
    std::env::split_paths(path?)
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(name))
        .find(|candidate| is_executable(candidate))
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}

#[cfg(test)]
mod tests;
