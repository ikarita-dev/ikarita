//! Work that nobody waits for (13a, "The map of the next compared point"): the
//! tool starts itself again, with no terminal and a low priority. The input of
//! that run is a pipe that this process holds: when it closes, also because
//! this process ended in any way, the run stops by itself, with its children.

use std::ffi::OsString;
use std::io::{self, Read as _};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;

use crate::call::kill_children_and;
use crate::child::use_half;

/// The priority of the run and of all that it starts: the program that the
/// person uses now comes first.
const LOW: i32 = 10;

/// A run in the background.
#[derive(Debug)]
pub struct Background(Child);

impl Background {
    /// Starts the program. It gets exactly the variables of `env`, and nobody
    /// sees what it prints.
    ///
    /// # Errors
    ///
    /// The error of the system when the program does not start.
    pub fn start(
        program: &Path,
        args: &[OsString],
        folder: &Path,
        env: &[(OsString, OsString)],
    ) -> io::Result<Background> {
        let mut command = Command::new(program);
        command.args(args).current_dir(folder);
        command.env_clear().envs(env.iter().cloned());
        command.stdin(Stdio::piped());
        command.stdout(Stdio::null()).stderr(Stdio::null());
        // A Ctrl+C is for the command of the terminal: this run then sees the
        // end of its input.
        command.process_group(0);
        Ok(Background(command.spawn()?))
    }

    /// Tells the run to stop, and does not wait for its end.
    pub fn stop(&mut self) {
        self.0.stdin = None;
    }

    /// True when the run ended.
    pub fn is_ended(&mut self) -> bool {
        // An error: there is no such child any more.
        !matches!(self.0.try_wait(), Ok(None))
    }
}

/// The side of the run: a low priority, half of the parse children, and
/// `stop` when the input ends, with no child left.
pub fn be_in_background(stop: impl FnOnce() + Send + 'static) {
    let _ = rustix::process::nice(LOW);
    use_half();
    thread::spawn(move || {
        // Nobody writes: the read ends with the input.
        let _ = io::stdin().read(&mut [0u8; 1]);
        kill_children_and(stop);
    });
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    fn ends(run: &mut Background) -> bool {
        let begin = Instant::now();
        while begin.elapsed() < Duration::from_secs(20) {
            if run.is_ended() {
                return true;
            }
            thread::sleep(Duration::from_millis(5));
        }
        false
    }

    #[test]
    fn a_run_goes_on_until_its_input_ends() {
        // It copies its input to its output, so it waits for the end.
        let start = || Background::start(Path::new("/bin/cat"), &[], Path::new("/"), &[]);
        let mut run = start().expect("a run");
        thread::sleep(Duration::from_millis(100));
        assert!(!run.is_ended());
        run.stop();
        assert!(ends(&mut run));
    }

    #[test]
    fn a_program_that_is_not_there() {
        let missing = Path::new("/no/such/program");
        assert!(Background::start(missing, &[], Path::new("/"), &[]).is_err());
    }
}
