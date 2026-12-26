//! The work of one run of a program: the time that the processor worked for
//! it and for each process that it started, and not the time of the clock,
//! which also counts the wait for other programs of the machine (D800).

use std::fs::{self, File};
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use super::rules::{Line, ROUNDS};

/// The last guard: a run that takes longer on the clock hangs or has a very
/// bad fault. The slowest run on a shared runner took 15.3 seconds (D800).
const GUARD: Duration = Duration::from_secs(120);

/// The lock of the speed tests: one measured run at a time, and none while
/// a test writes its trees.
static ALONE: Mutex<()> = Mutex::new(());

/// Takes the lock. A test that failed with the lock does not stop the
/// others.
pub fn alone() -> MutexGuard<'static, ()> {
    ALONE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What one run gives.
pub struct Run {
    /// The seconds of the processor.
    pub work: f64,
    pub stdout: String,
}

/// The seconds of `0m1.250s`, as `times` of the shell writes them.
fn seconds(text: &str) -> Option<f64> {
    let (minutes, rest) = text.trim().strip_suffix('s')?.split_once('m')?;
    Some(minutes.parse::<f64>().ok()? * 60.0 + rest.parse::<f64>().ok()?)
}

/// The work of the children of the shell: the last line of `times`.
fn work_of(times: &str) -> Option<f64> {
    times.lines().last()?.split_whitespace().map(seconds).sum()
}

/// Runs the command and measures it; `folder` gets its output. `times` is a
/// part of each POSIX shell, and it counts the processes that the program
/// waited for: the parse children, git, cargo.
pub fn run(command: &Command, folder: &Path) -> Run {
    let _alone = alone();
    let (out, err) = (folder.join("speed.out"), folder.join("speed.err"));
    let file = |path: &Path| Stdio::from(File::create(path).expect("a file for the output"));
    let mut shell = Command::new("/bin/sh");
    shell
        .args(["-c", "\"$0\" \"$@\"; code=$?; times >&2; exit $code"])
        .arg(command.get_program())
        .args(command.get_args())
        .env_clear()
        .envs(
            command
                .get_envs()
                .filter_map(|(key, value)| Some((key, value?))),
        )
        .stdin(Stdio::null())
        .stdout(file(&out))
        .stderr(file(&err))
        // A group of its own: the guard stops each process of the run.
        .process_group(0);
    if let Some(folder) = command.get_current_dir() {
        shell.current_dir(folder);
    }
    let started = Instant::now();
    let mut child = shell.spawn().expect("the shell runs");
    let status = loop {
        if let Some(status) = child.try_wait().expect("the state of the run") {
            break status;
        }
        if started.elapsed() > GUARD {
            let _ = Command::new("kill")
                .args(["-KILL", "--", &format!("-{}", child.id())])
                .status();
            let _ = child.wait();
            panic!("{command:?} did not end in {GUARD:?}");
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let text = |path: &Path| fs::read_to_string(path).expect("the output of the run");
    let times = text(&err);
    assert!(status.success(), "{command:?}: {times}");
    Run {
        work: work_of(&times).unwrap_or_else(|| panic!("no times in {times:?}")),
        stdout: text(&out),
    }
}

/// Writes the lines on the standard error of the test process, also of a
/// test that passes (a log of CI shows them).
pub fn report(round: usize, lines: &[Line]) {
    let mut stderr = std::io::stderr().lock();
    for line in lines {
        let mark = match (line.over, line.near) {
            (true, _) => "OVER ",
            (false, true) => "NEAR ",
            (false, false) => "",
        };
        let _ = writeln!(
            stderr,
            "speed: round {round} of {ROUNDS}: {mark}{}",
            line.text
        );
    }
}

#[test]
fn the_times_of_each_shell_are_read() {
    // bash of macOS, and dash of Linux.
    assert_eq!(work_of("0m0.002s 0m0.004s\n0m1.250s 0m0.250s\n"), Some(1.5));
    let dash = "a warning\n0m0.000000s 0m0.000000s\n1m2.500000s 0m0.500000s\n";
    assert_eq!(work_of(dash), Some(63.0));
    assert_eq!(work_of("no times"), None);
}
