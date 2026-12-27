//! The general runner: the search on the PATH, the folder, the input, the
//! environment and the time limit (03e, 10a).

use std::ffi::OsString;
use std::path::Path;
use std::time::{Duration, Instant};

use rustix::process::{Pid, test_kill_process};

use super::{Call, CallError, FIRST_WAIT, LONGEST_WAIT, find_program, longer};
use crate::support::{TempDir, lines, write_program};

const LIMIT: Duration = Duration::from_secs(10);

fn run(call: &Call) -> Result<super::Finished, CallError> {
    timed(call).0
}

/// The result and the time of the run, without the wait for the lock.
fn timed(call: &Call) -> (Result<super::Finished, CallError>, Duration) {
    let start = Instant::now();
    let result = call.run();
    (result, start.elapsed())
}

#[test]
fn finds_a_program_in_the_first_folder_of_the_path_that_has_it() {
    let first = TempDir::new();
    let second = TempDir::new();
    write_program(second.path(), "tool", "true");
    let expected = write_program(first.path(), "tool", "true");
    let path = std::env::join_paths([first.path(), second.path()]).expect("a PATH");
    assert_eq!(find_program("tool", Some(path.as_os_str())), Some(expected));
}

#[test]
fn does_not_find_a_program_that_is_not_there() {
    let folder = TempDir::new();
    let path = OsString::from(folder.path());
    assert_eq!(find_program("tool", Some(path.as_os_str())), None);
    assert_eq!(find_program("tool", None), None);
}

#[test]
fn does_not_find_a_file_that_is_not_executable() {
    let folder = TempDir::new();
    std::fs::write(folder.path().join("tool"), "#!/bin/sh\n").expect("a file");
    std::fs::create_dir(folder.path().join("dir")).expect("a folder");
    let path = OsString::from(folder.path());
    assert_eq!(find_program("tool", Some(path.as_os_str())), None);
    assert_eq!(find_program("dir", Some(path.as_os_str())), None);
}

#[test]
fn ignores_a_folder_of_the_path_that_is_empty_or_relative() {
    let folder = TempDir::new();
    write_program(folder.path(), "tool", "true");
    // An empty entry and a relative entry name the current folder of the
    // tool: a program of the repository must never run in its place.
    let path = OsString::from(":.:relative");
    assert_eq!(find_program("tool", Some(path.as_os_str())), None);
}

#[test]
fn a_name_with_a_slash_is_never_searched() {
    let folder = TempDir::new();
    write_program(folder.path(), "tool", "true");
    let path = OsString::from(folder.path().parent().expect("a parent"));
    let name = format!(
        "{}/tool",
        folder.path().file_name().expect("a name").to_string_lossy()
    );
    assert_eq!(find_program(&name, Some(path.as_os_str())), None);
}

#[test]
fn gives_the_output_the_folder_and_an_empty_input() {
    let folder = TempDir::new();
    let program = write_program(
        folder.path(),
        "tool",
        "cat; pwd -P; echo \"$1 $2\"; echo error >&2; exit 3",
    );
    let call = Call::new(program, folder.path(), LIMIT).args(["one", "two"]);
    let finished = run(&call).expect("a finished run");
    let real = folder.path().canonicalize().expect("a real folder");
    assert_eq!(
        lines(&finished.stdout),
        [real.to_string_lossy().into_owned(), "one two".to_owned()]
    );
    assert_eq!(finished.stderr, b"error\n");
    assert!(!finished.success());
    assert_eq!(finished.code, Some(3));
}

#[test]
fn gives_the_bytes_of_a_file_as_the_input() {
    let folder = TempDir::new();
    let program = write_program(folder.path(), "tool", "cat");
    let input = folder.path().join("input");
    std::fs::write(&input, b"one\0two\n").expect("a file");
    let call = Call::new(program, folder.path(), LIMIT).stdin_file(&input);
    let finished = run(&call).expect("a finished run");
    assert_eq!(finished.stdout, b"one\0two\n");
    // A file that cannot be opened: the program does not start.
    let missing = Call::new("/bin/cat", folder.path(), LIMIT).stdin_file(folder.path().join("no"));
    assert!(matches!(run(&missing), Err(CallError::Start(_))));
}

#[test]
fn a_run_that_succeeds() {
    let folder = TempDir::new();
    let program = write_program(folder.path(), "tool", "true");
    let finished = run(&Call::new(program, folder.path(), LIMIT)).expect("a finished run");
    assert!(finished.success());
    assert_eq!(finished.code, Some(0));
}

#[test]
fn the_variables_of_the_call_are_over_the_values_of_the_person() {
    let folder = TempDir::new();
    let program = write_program(
        folder.path(),
        "tool",
        "echo \"$HOME|$EMPTY|${EMPTY-unset}\"",
    );
    let call = Call::new(program, folder.path(), LIMIT)
        .env("HOME", "/nowhere")
        .env("EMPTY", "");
    let finished = run(&call).expect("a finished run");
    assert_eq!(lines(&finished.stdout), ["/nowhere||"]);
}

#[test]
fn an_empty_environment_gives_only_the_variables_of_the_call() {
    let folder = TempDir::new();
    let program = write_program(folder.path(), "tool", "echo \"${HOME-unset}|$ONLY\"");
    let call = Call::new(program, folder.path(), LIMIT)
        .env_clear()
        .env("ONLY", "this");
    let finished = run(&call).expect("a finished run");
    assert_eq!(lines(&finished.stdout), ["unset|this"]);
}

const SHORT: Duration = Duration::from_millis(200);
/// A limit in which a slow or busy computer starts a shell that writes a file.
const START: Duration = Duration::from_secs(2);

/// True when the process with the number in the file still runs. A killed
/// process can stay a zombie for a short time, until the system reaps it.
fn still_runs(pid_file: &Path) -> bool {
    let text = std::fs::read_to_string(pid_file).expect("a pid file");
    let pid = text
        .trim()
        .parse()
        .ok()
        .and_then(Pid::from_raw)
        .expect("a pid");
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(2) {
        if test_kill_process(pid).is_err() {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}

#[test]
fn a_program_that_closes_its_output_just_before_its_end_is_not_waited_for_longer() {
    let folder = TempDir::new();
    // Each program does this for a moment: the system closes its files, and
    // then says that it ended. The shell counts, because the start of one
    // more program takes a long time on a slow computer.
    let work = "i=0; while [ $i -lt 300 ]; do i=$((i+1)); done";
    let closes = write_program(folder.path(), "closes", &format!("exec >&- 2>&-; {work}"));
    let keeps = write_program(folder.path(), "keeps", work);
    let [closes, keeps] = [closes, keeps].map(|tool| Call::new(tool, folder.path(), LIMIT));
    // The start of the shell takes the same time in both. A busy computer
    // slows some runs, and by chance a run has no wait: so not the fastest one,
    // but the tenth of 40.
    let mut times = [Vec::new(), Vec::new()];
    for _ in 0..40 {
        times[0].push(timed(&closes).1);
        times[1].push(timed(&keeps).1);
    }
    let [closes, keeps] = times.map(|mut times| {
        times.sort_unstable();
        times[10]
    });
    assert!(
        closes < keeps + LONGEST_WAIT / 2,
        "{closes:?} and {keeps:?}"
    );
}

#[test]
fn stops_a_run_after_its_time_limit() {
    let folder = TempDir::new();
    let program = write_program(folder.path(), "tool", "exec sleep 30");
    let (result, elapsed) = timed(&Call::new(program, folder.path(), SHORT));
    assert!(matches!(result, Err(CallError::TimedOut)), "{result:?}");
    assert!(elapsed < LIMIT);
}

#[test]
fn a_program_that_closes_its_output_and_lives_on_stops_at_the_time_limit() {
    let folder = TempDir::new();
    let pid_file = folder.path().join("pid");
    let body = format!(
        "exec >&- 2>&-; sleep 30 & echo $! > '{}'; wait",
        pid_file.display()
    );
    let program = write_program(folder.path(), "tool", &body);
    let (result, elapsed) = timed(&Call::new(program, folder.path(), START));
    assert!(matches!(result, Err(CallError::TimedOut)), "{result:?}");
    assert!(elapsed >= START && elapsed < LIMIT);
    assert!(!still_runs(&pid_file));
}

#[test]
fn the_exit_code_of_a_program_that_closed_its_output_long_before_its_end() {
    let folder = TempDir::new();
    let body = "echo out; exec >&- 2>&-; sleep 0.1; exit 3";
    let program = write_program(folder.path(), "tool", body);
    let finished = run(&Call::new(program, folder.path(), LIMIT)).expect("a finished run");
    assert_eq!(finished.code, Some(3));
    assert_eq!(finished.stdout, b"out\n");
}

#[test]
fn the_waits_for_the_end_of_a_program_grow_to_the_longest_wait() {
    let (mut wait, mut sum, mut looks) = (FIRST_WAIT, Duration::ZERO, 0);
    while sum < Duration::from_secs(1) {
        sum += wait;
        wait = longer(wait);
        looks += 1;
    }
    assert_eq!(wait, LONGEST_WAIT);
    assert!(looks < 60, "{looks} looks in one second");
}

#[test]
fn the_time_limit_kills_each_program_of_the_group() {
    let folder = TempDir::new();
    let pid_file = folder.path().join("pid");
    // The shell waits for its child; the child keeps the pipes open.
    let body = format!("sleep 30 & echo $! > '{}'; wait", pid_file.display());
    let program = write_program(folder.path(), "tool", &body);
    let (result, elapsed) = timed(&Call::new(program, folder.path(), START));
    assert!(matches!(result, Err(CallError::TimedOut)), "{result:?}");
    assert!(elapsed < LIMIT);
    assert!(!still_runs(&pid_file));
}

#[test]
fn a_program_that_exits_and_leaves_a_child_gives_its_output_and_the_child_is_killed() {
    let folder = TempDir::new();
    let pid_file = folder.path().join("pid");
    let body = format!("echo out; sleep 30 & echo $! > '{}'", pid_file.display());
    let program = write_program(folder.path(), "tool", &body);
    let (finished, elapsed) = timed(&Call::new(program, folder.path(), LIMIT));
    let finished = finished.expect("a finished run");
    assert_eq!(finished.stdout, b"out\n");
    assert!(finished.success());
    assert!(elapsed < LIMIT);
    assert!(!still_runs(&pid_file));
}

#[test]
fn the_error_of_a_call_has_a_text() {
    assert_eq!(
        CallError::TimedOut.to_string(),
        "the program did not stop in its time limit"
    );
    let error = CallError::Start(std::io::Error::other("no folder"));
    assert_eq!(error.to_string(), "the program could not start: no folder");
    assert!(std::error::Error::source(&error).is_some());
}

#[test]
fn a_folder_that_does_not_exist_is_an_error_to_start() {
    let folder = TempDir::new();
    let program = write_program(folder.path(), "tool", "true");
    let missing = folder.path().join("missing");
    let result = run(&Call::new(program, Path::new(&missing), LIMIT));
    assert!(matches!(result, Err(CallError::Start(_))), "{result:?}");
}

#[test]
fn a_large_output_on_both_streams_does_not_block_the_run() {
    let folder = TempDir::new();
    let program = write_program(
        folder.path(),
        "tool",
        "i=0; while [ $i -lt 2000 ]; do echo 0123456789012345678901234567890123456789; \
         echo 0123456789012345678901234567890123456789 >&2; i=$((i+1)); done",
    );
    let finished = run(&Call::new(program, folder.path(), LIMIT)).expect("a finished run");
    assert_eq!(finished.stdout.len(), 2000 * 41);
    assert_eq!(finished.stderr.len(), 2000 * 41);
}
