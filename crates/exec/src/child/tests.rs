use std::path::Path;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use ikarita_model::{ParseChannel, ParseStop, ParseUnit, ReaderId};

use super::{ChildProgram, ParseChildren, first_line};
use crate::call::running_groups;
use crate::support::{TempDir, write_program};

pub(super) const VERSION: &str = "9.8.7";

/// A fake parse child: it writes the first line `first`, notes its start
/// and its number in the folder, then runs the body for each request
/// `$line`.
pub(super) fn child(folder: &Path, first: &str, body: &str) -> ParseChildren {
    let script = format!(
        "echo x >> starts\necho $$ > pid\necho '{first}'\nwhile IFS= read -r line; do\n{body}\ndone"
    );
    let program = write_program(folder, "child", &script);
    let program = ChildProgram {
        program,
        version: VERSION.to_owned(),
        test: None,
    };
    ParseChildren::new(program, ReaderId::Rust, folder.to_owned())
}

pub(super) fn starts(folder: &Path) -> usize {
    std::fs::read_to_string(folder.join("starts"))
        .unwrap_or_default()
        .lines()
        .count()
}

fn pid(folder: &Path) -> u32 {
    std::fs::read_to_string(folder.join("pid"))
        .expect("the child wrote its number")
        .trim()
        .parse()
        .expect("a number")
}

fn alive(pid: u32) -> bool {
    std::process::Command::new("/bin/kill")
        .args(["-0", &pid.to_string()])
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

const SECOND: Duration = Duration::from_secs(10);

#[test]
fn a_child_serves_many_requests_and_is_recorded_while_it_runs() {
    let folder = TempDir::new();
    let mut channel = child(
        folder.path(),
        &first_line(VERSION),
        "printf '+%s\\n' \"$line\"",
    );
    assert_eq!(channel.ask(b"{\"a\":1}", SECOND), Ok(b"{\"a\":1}".to_vec()));
    assert_eq!(channel.ask(b"two", SECOND), Ok(b"two".to_vec()));
    assert_eq!(starts(folder.path()), 1);
    let pid = pid(folder.path());
    assert!(running_groups().contains(&pid));
    drop(channel);
    assert!(!running_groups().contains(&pid));
    assert!(!alive(pid));
}

#[test]
fn a_child_that_ends_after_its_work_is_started_again() {
    let folder = TempDir::new();
    let mut channel = child(
        folder.path(),
        &first_line(VERSION),
        "printf '.%s\\n' \"$line\"; exit 0",
    );
    assert_eq!(channel.ask(b"one", SECOND), Ok(b"one".to_vec()));
    assert_eq!(channel.ask(b"two", SECOND), Ok(b"two".to_vec()));
    assert_eq!(starts(folder.path()), 2);
}

#[test]
fn a_child_that_stops_one_time_is_started_again_for_the_same_request() {
    let folder = TempDir::new();
    let body =
        "if [ ! -f stopped ]; then echo > stopped; kill -9 $$; fi\nprintf '+%s\\n' \"$line\"";
    let mut channel = child(folder.path(), &first_line(VERSION), body);
    assert_eq!(channel.ask(b"one", SECOND), Ok(b"one".to_vec()));
    assert_eq!(starts(folder.path()), 2);
}

#[test]
fn a_child_that_stops_two_times_stops_the_request() {
    let folder = TempDir::new();
    let mut channel = child(folder.path(), &first_line(VERSION), "exit 3");
    assert_eq!(channel.ask(b"one", SECOND), Err(ParseStop::Stopped));
    assert_eq!(starts(folder.path()), 2);
    // A half reply is a stop too.
    let folder = TempDir::new();
    let mut channel = child(
        folder.path(),
        &first_line(VERSION),
        "printf '+half'; exit 0",
    );
    assert_eq!(channel.ask(b"one", SECOND), Err(ParseStop::Stopped));
}

#[test]
fn a_child_at_its_time_limit_is_killed_and_not_started_again() {
    let folder = TempDir::new();
    let mut channel = child(folder.path(), &first_line(VERSION), "sleep 30");
    let started = Instant::now();
    let asked = channel.ask(b"one", Duration::from_millis(400));
    assert_eq!(asked, Err(ParseStop::Stopped));
    assert!(started.elapsed() < Duration::from_secs(5));
    assert_eq!(starts(folder.path()), 1);
    let pid = pid(folder.path());
    assert!(!alive(pid));
    assert!(!running_groups().contains(&pid));
}

#[test]
fn a_large_request_to_a_child_that_does_not_read_stops_at_the_limit() {
    let folder = TempDir::new();
    let mut channel = child(folder.path(), &first_line(VERSION), "sleep 30");
    // The first request fills nothing; the child then sleeps and never
    // reads, so the second write cannot finish.
    let _ = channel.ask(b"one", Duration::from_millis(200));
    let large = vec![b'x'; 4 << 20];
    let started = Instant::now();
    assert_eq!(
        channel.ask(&large, Duration::from_millis(400)),
        Err(ParseStop::Stopped)
    );
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn a_child_of_another_version_or_none_fails() {
    let folder = TempDir::new();
    let mut channel = child(folder.path(), &first_line("1.0.0"), "printf '+x\\n'");
    let Err(ParseStop::Failed { message }) = channel.ask(b"one", SECOND) else {
        panic!("a failure");
    };
    assert!(message.contains("did not start"), "{message}");
    assert!(message.contains("1.0.0"), "{message}");
    let missing = ChildProgram {
        program: folder.path().join("none"),
        version: VERSION.to_owned(),
        test: None,
    };
    let mut channel = ParseChildren::new(missing, ReaderId::Go, folder.path().to_owned());
    assert!(matches!(
        channel.ask(b"one", SECOND),
        Err(ParseStop::Failed { .. })
    ));
}

#[test]
fn the_child_gets_its_arguments_the_folder_and_only_the_test_variable() {
    let folder = TempDir::new();
    let script = format!(
        "echo '{}'\nwhile IFS= read -r line; do printf '+%s|%s|%s|%s\\n' \"$1 $2\" \"$(pwd -P)\" \"${{HOME-none}}\" \"${{{}-none}}\"; done",
        first_line(VERSION),
        super::test_variable()
    );
    let program = write_program(folder.path(), "child", &script);
    let program = ChildProgram {
        program,
        version: VERSION.to_owned(),
        test: Some("abort:x".into()),
    };
    let mut channel = ParseChildren::new(program, ReaderId::Go, folder.path().to_owned());
    let reply = channel.ask(b"one", SECOND).expect("a reply");
    let resolved = folder.path().canonicalize().expect("the folder");
    let expected = format!("__parse-child go|{}|none|abort:x", resolved.display());
    assert_eq!(String::from_utf8_lossy(&reply), expected);
}

/// The replies of the channel for the requests, by their place: each one is
/// a small file.
fn all(channel: &mut ParseChildren, requests: &[&str]) -> Vec<Result<String, ParseStop>> {
    replies(channel, requests, 10)
}

/// The replies for the requests, each one for a file of so many bytes.
pub(super) fn replies(
    channel: &mut ParseChildren,
    requests: &[&str],
    bytes: u64,
) -> Vec<Result<String, ParseStop>> {
    let units: Vec<ParseUnit> = requests
        .iter()
        .map(|request| ParseUnit {
            request: request.as_bytes().to_vec(),
            path: None,
            files: 1,
            bytes,
        })
        .collect();
    let replies = vec![OnceLock::new(); units.len()];
    channel.ask_all(&units, &|at: usize, reply: Result<Vec<u8>, ParseStop>| {
        let reply = reply.map(|reply| String::from_utf8_lossy(&reply).into_owned());
        assert!(replies[at].set(reply).is_ok(), "one reply for {at}");
    });
    let replies = replies.into_iter().map(OnceLock::into_inner);
    replies.map(|reply| reply.expect("a reply")).collect()
}

#[test]
fn many_requests_wait_at_one_child_and_only_the_one_that_stops_it_is_lost() {
    let folder = TempDir::new();
    // `bad` stops the child, and
    // `last` is the end of its work.
    let body = "case $line in bad) exit 1;; last) printf '.%s\\n' \"$line\"; exit 0;; *) printf '+%s\\n' \"$line\";; esac";
    let mut channel = child(folder.path(), &first_line(VERSION), body);
    let mut requests: Vec<String> = (0..300).map(|at| format!("r{at}")).collect();
    requests[70] = "bad".to_owned();
    requests[71] = "bad".to_owned();
    requests[90] = "last".to_owned();
    requests[299] = "last".to_owned();
    let texts: Vec<&str> = requests.iter().map(String::as_str).collect();
    let replies = all(&mut channel, &texts);
    for (request, reply) in requests.iter().zip(&replies) {
        if request == "bad" {
            assert_eq!(reply, &Err(ParseStop::Stopped));
        } else {
            assert_eq!(reply.as_ref(), Ok(request));
        }
    }
    // The first; two for each `bad`; one after `last`.
    assert_eq!(starts(folder.path()), 6);
}

#[test]
fn large_requests_and_large_replies_do_not_wait_for_each_other() {
    let folder = TempDir::new();
    let mut channel = child(
        folder.path(),
        &first_line(VERSION),
        "printf '+%s\\n' \"$line\"",
    );
    let large = "x".repeat(100_000);
    let texts = vec![large.as_str(); 20];
    let replies = all(&mut channel, &texts);
    assert!(replies.iter().all(|reply| reply.as_deref() == Ok(&large)));
}

#[test]
fn a_child_that_does_not_start_gives_its_failure_to_each_request() {
    let folder = TempDir::new();
    let mut channel = child(folder.path(), &first_line("1.0.0"), "cat");
    let replies = all(&mut channel, &["a"; 200]);
    let failed = |reply: &Result<_, _>| matches!(reply, Err(ParseStop::Failed { .. }));
    assert!(replies.iter().all(failed));
}

/// Finds nothing, and notes what it can keep.
#[derive(Clone, Debug, Default)]
struct Notes(std::sync::Arc<std::sync::Mutex<Vec<Note>>>);

/// The end of a hash, and the reply.
type Note = (u8, Vec<u8>);

impl super::kept::Shelves for Notes {
    fn of(&self, _: ReaderId) -> Option<Box<dyn super::kept::Shelf>> {
        Some(Box::new(self.clone()))
    }
}

impl super::kept::Shelf for Notes {
    fn find(&self, _: &Path, units: &[ParseUnit], _: &ikarita_model::Give) -> Vec<usize> {
        (0..units.len()).collect()
    }

    fn keep(&self, _: &ParseUnit, source: &super::Source, reply: &[u8]) {
        let note = (source[31], reply.to_vec());
        self.0.lock().expect("the notes").push(note);
    }
}

#[test]
fn only_a_reply_with_the_hash_of_its_file_is_kept() {
    let folder = TempDir::new();
    let hash = format!("{:064x}", 0x2a);
    let body = format!(
        "case $line in with) printf '+#{hash} \"%s\"\\n' \"$line\";; bad) printf '+#{} x\\n' 12;; stop) exit 1;; *) printf '+%s\\n' \"$line\";; esac",
        "z".repeat(62)
    );
    let notes = Notes::default();
    let channel = child(folder.path(), &first_line(VERSION), &body);
    let mut channel = channel.with_shelves(Some(std::sync::Arc::new(notes.clone())));
    let got = replies(&mut channel, &["with", "none", "bad", "stop"], 200_000);
    assert_eq!(got[0].as_deref(), Ok("\"with\""));
    assert_eq!(got[1].as_deref(), Ok("none"));
    assert!(got[2].as_ref().is_ok_and(|reply| reply.starts_with('#')));
    assert_eq!(got[3], Err(ParseStop::Stopped));
    let kept = notes.0.lock().expect("the notes");
    assert_eq!(*kept, [(0x2a, b"\"with\"".to_vec())]);
}
