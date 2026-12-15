//! The looks (13a, "The looks"): the format of the file, the record
//! through the library function that `open` calls, the worktrees that
//! share the looks, two records at the same time, and a record that fails.

use std::fs::{self, File};
use std::time::{Duration, Instant};

use ikarita::history::looks::{Look, read_looks, record};
use ikarita::messages::look_not_recorded;

use crate::history::support::{Hist, history};

/// 2026-12-10T08:00:00Z.
const TIME: i64 = 1_796_889_600;

fn hex(number: usize) -> String {
    format!("{number:040x}")
}

#[test]
fn a_look_is_the_commit_of_head_and_the_time_in_utc() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let first = hist.rev("HEAD");
    let repository = hist.repository();
    let history = history(&hist, &repository);
    let look = history.record_look_at(TIME).expect("a look");
    assert_eq!(
        look,
        Some(Look {
            commit: first.clone(),
            time: TIME
        })
    );
    hist.repo.write("src/new.rs", "//! New.\n");
    let second = hist.commit("2026-11-02T00:00:00Z");
    history.record_look_at(TIME + 60).expect("a look");
    // The same commit again: its line moves to the end.
    let repository = hist.repository();
    let history_again = crate::history::support::history(&hist, &repository);
    hist.repo.git(&["checkout", "-q", &first]);
    history_again.record_look_at(TIME + 120).expect("a look");
    let text = fs::read_to_string(hist.tool_folder().join("looks")).expect("the looks");
    assert_eq!(
        text,
        format!("ikarita looks 1\n{second} 2026-12-10T08:01:00Z\n{first} 2026-12-10T08:02:00Z\n")
    );
    assert!(hist.tool_folder().join("looks.lock").is_file());
    let names: Vec<String> = fs::read_dir(hist.tool_folder())
        .expect("a folder")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        names.iter().all(|name| !name.contains(".tmp-")),
        "{names:?}"
    );
}

#[test]
fn a_repository_with_no_commit_has_no_look() {
    let hist = Hist::new();
    hist.repo.write("a.txt", "a\n");
    let repository = hist.repository();
    let history = history(&hist, &repository);
    assert_eq!(history.record_look_at(TIME), Ok(None));
    assert!(!hist.tool_folder().join("looks").exists());
}

#[test]
fn a_line_that_has_not_the_form_is_ignored_and_not_written_again() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let head = hist.rev("HEAD");
    fs::create_dir_all(hist.tool_folder()).expect("a folder");
    let good = hex(1);
    let upper = format!("{:040X}", 0xabc_usize);
    let text = format!(
        "ikarita looks 1\n{good} 2026-12-01T00:00:00Z\n{} 2026-12-01T00:00:00Z\n{good}  2026-12-01T00:00:00Z\nABCDEF 2026-12-01T00:00:00Z\n{} 2026-13-01T00:00:00Z\n{} 2026-12-01T00:00:00\nnot a look\n",
        upper,
        hex(3),
        hex(4),
    );
    fs::write(hist.tool_folder().join("looks"), text).expect("the looks");
    assert_eq!(
        read_looks(&hist.common()),
        [Look {
            commit: good.clone(),
            time: 1_796_083_200
        }]
    );
    let repository = hist.repository();
    history(&hist, &repository)
        .record_look_at(TIME)
        .expect("a look");
    let text = fs::read_to_string(hist.tool_folder().join("looks")).expect("the looks");
    assert_eq!(
        text,
        format!("ikarita looks 1\n{good} 2026-12-01T00:00:00Z\n{head} 2026-12-10T08:00:00Z\n")
    );
    // With no header, the tool reads no look.
    fs::write(
        hist.tool_folder().join("looks"),
        format!("ikarita looks 2\n{good} 2026-12-01T00:00:00Z\n"),
    )
    .expect("the looks");
    assert_eq!(read_looks(&hist.common()), []);
    record(&hist.common(), &head, TIME).expect("a look");
    let text = fs::read_to_string(hist.tool_folder().join("looks")).expect("the looks");
    assert_eq!(
        text,
        format!("ikarita looks 1\n{head} 2026-12-10T08:00:00Z\n")
    );
}

#[test]
fn at_most_200_looks_and_the_oldest_goes() {
    let hist = Hist::new();
    fs::create_dir_all(hist.tool_folder()).expect("a folder");
    let mut text = String::from("ikarita looks 1\n");
    for number in 0..200 {
        text.push_str(&format!("{} 2026-12-01T00:00:00Z\n", hex(number)));
    }
    fs::write(hist.tool_folder().join("looks"), text).expect("the looks");
    let sha256 = format!("{:064x}", 7);
    record(&hist.common(), &sha256, TIME).expect("a look");
    let looks = read_looks(&hist.common());
    assert_eq!(looks.len(), 200);
    assert_eq!(looks[0].commit, hex(1));
    assert_eq!(looks[199].commit, sha256);
}

#[test]
fn the_worktrees_of_a_clone_share_the_looks() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let other = hist.repo.folder().join("other");
    let other_text = other.to_string_lossy().into_owned();
    hist.repo
        .git(&["worktree", "add", "-q", "-b", "other", &other_text]);
    let repository = hist.repository_in(&other);
    history(&hist, &repository)
        .record_look_at(TIME)
        .expect("a look");
    let looks = read_looks(&hist.common());
    assert_eq!(looks.len(), 1);
    assert_eq!(looks[0].commit, hist.rev("HEAD"));
}

#[test]
fn two_records_at_the_same_time_lose_no_look() {
    let hist = Hist::new();
    let common = hist.common();
    std::thread::scope(|scope| {
        for start in [0, 1] {
            let common = &common;
            scope.spawn(move || {
                for number in (start..60).step_by(2) {
                    record(common, &hex(number), TIME).expect("a look");
                }
            });
        }
    });
    let mut commits: Vec<String> = read_looks(&common)
        .into_iter()
        .map(|look| look.commit)
        .collect();
    commits.sort();
    assert_eq!(commits, (0..60).map(hex).collect::<Vec<_>>());
}

#[test]
fn a_lock_that_stays_taken_fails_after_two_seconds() {
    let hist = Hist::new();
    fs::create_dir_all(hist.tool_folder()).expect("a folder");
    let lock = File::create(hist.tool_folder().join("looks.lock")).expect("a lock file");
    lock.lock().expect("the lock");
    let start = Instant::now();
    let reason = record(&hist.common(), &hex(1), TIME).expect_err("no look");
    assert!(start.elapsed() >= Duration::from_secs(2));
    assert_eq!(reason, "the file of the looks is locked by another run");
    assert!(!hist.tool_folder().join("looks").exists());
    drop(lock);
    assert_eq!(
        look_not_recorded(&reason).message,
        "could not record this look (the file of the looks is locked by another run). The next open compares as if this look did not happen."
    );
}

#[test]
fn a_folder_that_cannot_be_written_gives_the_reason() {
    use std::os::unix::fs::PermissionsExt;
    let hist = Hist::new();
    let common = hist.common();
    fs::set_permissions(&common, fs::Permissions::from_mode(0o555)).expect("a mode");
    let result = record(&common, &hex(1), TIME);
    fs::set_permissions(&common, fs::Permissions::from_mode(0o755)).expect("a mode");
    let Err(reason) = result else {
        // The tests run as a user who can write each folder (root).
        return;
    };
    assert!(reason.contains("cannot be written"), "{reason}");
    assert!(!reason.contains("os error"), "{reason}");
}
