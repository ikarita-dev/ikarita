//! The general runner: the search on the PATH, the folder, the input, the
//! environment and the time limit (03e, 10a).

use std::ffi::OsString;
use std::path::Path;
use std::time::{Duration, Instant};

use super::{Call, CallError, find_program};
use crate::support::{TempDir, lines, starting, write_program};

const LIMIT: Duration = Duration::from_secs(10);

fn run(call: &Call) -> Result<super::Finished, CallError> {
    let _guard = starting();
    call.run()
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
    assert!(!finished.success);
    assert_eq!(finished.code, Some(3));
}

#[test]
fn a_run_that_succeeds() {
    let folder = TempDir::new();
    let program = write_program(folder.path(), "tool", "true");
    let finished = run(&Call::new(program, folder.path(), LIMIT)).expect("a finished run");
    assert!(finished.success);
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
fn stops_a_run_after_its_time_limit() {
    let folder = TempDir::new();
    let program = write_program(folder.path(), "tool", "exec sleep 30");
    let start = Instant::now();
    let result = run(&Call::new(program, folder.path(), Duration::from_secs(1)));
    assert!(matches!(result, Err(CallError::TimedOut)), "{result:?}");
    assert!(start.elapsed() < Duration::from_secs(10));
}

#[test]
fn the_time_limit_holds_when_a_child_of_the_program_keeps_the_output_open() {
    let folder = TempDir::new();
    // The shell waits for its child; the child keeps the pipes open after
    // the shell is stopped.
    let program = write_program(folder.path(), "tool", "sleep 5 & wait");
    let start = Instant::now();
    let result = run(&Call::new(program, folder.path(), Duration::from_secs(1)));
    assert!(matches!(result, Err(CallError::TimedOut)), "{result:?}");
    assert!(start.elapsed() < Duration::from_secs(4));
}

#[test]
fn a_program_that_exits_but_leaves_a_child_with_the_output_open_stops_at_the_limit() {
    let folder = TempDir::new();
    let program = write_program(folder.path(), "tool", "sleep 5 &");
    let start = Instant::now();
    let result = run(&Call::new(program, folder.path(), Duration::from_secs(1)));
    assert!(matches!(result, Err(CallError::TimedOut)), "{result:?}");
    assert!(start.elapsed() < Duration::from_secs(4));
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
