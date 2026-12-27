//! The start of a program that may keep running, for the program that
//! opens the browser (10c, "The browser"): an empty standard input, the
//! output to nowhere, and a wait of at most a time. The tool never stops
//! it, and a signal to the tool does not stop it.

use std::ffi::{OsStr, OsString};
use std::io;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// The longest wait between two looks at the program.
const STEP: Duration = Duration::from_millis(20);

/// What the program did in the time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Launched {
    /// It stopped with this exit code; `None` when a signal stopped it.
    Exited(Option<i32>),
    /// It still runs after the time.
    Running,
}

/// Starts the program with the arguments in the folder, in a group of its
/// own, and waits for it at most for the time. The program gets exactly
/// the variables of `env`.
///
/// # Errors
///
/// The error of the system when the program does not start, or when the
/// wait fails.
pub fn launch(
    program: &Path,
    args: &[&OsStr],
    folder: &Path,
    env: &[(OsString, OsString)],
    time: Duration,
) -> io::Result<Launched> {
    let mut child = Command::new(program)
        .args(args)
        .current_dir(folder)
        .env_clear()
        .envs(env.iter().map(|(key, value)| (key, value)))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()?;
    let deadline = Instant::now() + time;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Launched::Exited(status.code()));
        }
        let now = Instant::now();
        if now >= deadline {
            // The child is not reaped: the system gives it to the first
            // process when the tool stops.
            return Ok(Launched::Running);
        }
        thread::sleep((deadline - now).min(STEP));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{Launched, launch};
    use crate::support::{TempDir, write_program};

    #[test]
    fn the_exit_code_and_a_program_that_keeps_running() {
        let folder = TempDir::new();
        let ok = write_program(folder.path(), "ok", "exit 0");
        let fails = write_program(folder.path(), "fails", "exit 3");
        let sleeps = write_program(folder.path(), "sleeps", "sleep 30");
        // A slow computer starts the first two in this time too.
        let long = Duration::from_secs(20);
        let time = Duration::from_millis(500);
        let run = |program, time| launch(program, &[], folder.path(), &[], time);
        let run = |program, time| run(program, time).expect("it starts");
        assert_eq!(run(&ok, long), Launched::Exited(Some(0)));
        assert_eq!(run(&fails, long), Launched::Exited(Some(3)));
        let started = std::time::Instant::now();
        assert_eq!(run(&sleeps, time), Launched::Running);
        assert!(started.elapsed() < long);
        assert!(launch(&folder.path().join("none"), &[], folder.path(), &[], time).is_err());
    }
}
