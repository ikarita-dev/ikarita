//! The ages of an older `HEAD` (13b): what git said at a commit is used
//! again after new commits, only where it is the same. Each test compares
//! the ages with a cache and with none.

use std::fs;

use ikarita::history::DescriptionAge;

use crate::history::ages::{ages, change_lib, in_one_pass};
use crate::history::support::{Hist, VERSION};

fn cache(hist: &Hist) -> std::path::PathBuf {
    hist.tool_folder().join("cache").join(VERSION)
}

/// The ages after the commits before this call; the ones with the cache, the
/// ones with none and the ones of one pass over the history are the same. Then
/// the cache is the one of `HEAD`.
pub fn same(hist: &Hist) -> Vec<DescriptionAge> {
    let with = ages(hist);
    fs::remove_dir_all(cache(hist)).expect("the cache");
    let without = ages(hist);
    assert_eq!(with, without);
    assert_eq!(in_one_pass(hist), without);
    without
}

/// Marks each count of the kept files: a marked age was not asked again.
fn mark(hist: &Hist) {
    for file in fs::read_dir(cache(hist)).expect("the cache").flatten() {
        let text = fs::read_to_string(file.path()).expect("a file");
        let mut json: serde_json::Value = serde_json::from_str(&text).expect("JSON");
        if let Some(entries) = json["ages"].as_array_mut() {
            entries
                .iter_mut()
                .for_each(|entry| entry["after"] = 77.into());
            fs::write(file.path(), json.to_string()).expect("a file");
        }
    }
}

/// The parts whose age was not asked again.
fn kept(hist: &Hist) -> Vec<String> {
    let all = ages(hist);
    let kept = all.iter().filter(|age| age.after == Some(77));
    let kept = kept.map(|age| age.part.to_string()).collect();
    fs::remove_dir_all(cache(hist)).expect("the cache");
    kept
}

pub const LINES: &str = "src/billing/lines.rs";

pub fn add(hist: &Hist, path: &str, text: &str) {
    let old = hist.repo.read(path);
    hist.repo.write(path, &format!("{old}{text}"));
}

#[test]
fn only_the_parts_of_the_changed_files_are_asked_again() {
    let hist = Hist::with_example("rust-module-files", "2026-11-01T00:00:00Z");
    let all = ages(&hist).len();
    mark(&hist);
    add(&hist, LINES, "\npub fn more() {}\n");
    hist.commit("2026-11-02T00:00:00Z");
    let kept = kept(&hist);
    assert!(!kept.is_empty() && kept.len() < all, "{kept:?}");
    assert!(!kept.contains(&"module:shop-files::billing::lines".to_owned()));
    // Two commits later, the ages of the first commit are still used.
    ages(&hist);
    mark(&hist);
    hist.commit("2026-11-03T00:00:00Z");
    hist.commit("2026-11-04T00:00:00Z");
    assert_eq!(self::kept(&hist).len(), all);
}

#[test]
fn a_change_that_a_later_commit_takes_back_counts() {
    let hist = Hist::with_example("rust-module-files", "2026-11-01T00:00:00Z");
    let before = hist.repo.read(LINES);
    same(&hist);
    hist.repo.write(LINES, &before.replace("//! ", "//! New: "));
    hist.commit("2026-11-02T00:00:00Z");
    hist.repo.write(LINES, &before);
    let back = hist.commit("2026-11-03T00:00:00Z");
    let all = same(&hist);
    let lines = crate::history::ages::age_of(&all, "module:shop-files::billing::lines");
    assert_eq!(lines.commit, Some(back));
}

#[test]
fn a_merge_and_a_merge_that_brings_back_the_old_content() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let git = |args: &[&str]| hist.repo.git(args);
    let main = git(&["branch", "--show-current"]).trim().to_owned();
    git(&["checkout", "-q", "-b", "side"]);
    change_lib(&hist, "notes.len() + 1");
    hist.commit("2026-11-02T00:00:00Z");
    git(&["checkout", "-q", &main]);
    hist.repo.write("other.txt", "1");
    hist.commit("2026-11-03T00:00:00Z");
    same(&hist);
    git(&[
        "merge",
        "-q",
        "--no-ff",
        "--no-verify",
        "-m",
        "merge",
        "side",
    ]);
    same(&hist);
    // The merge keeps the files of this side: the count of the file goes on
    // over the first parent with the same content.
    git(&["checkout", "-q", "-b", "second"]);
    change_lib(&hist, "notes.len() + 2");
    hist.commit("2026-11-04T00:00:00Z");
    git(&["checkout", "-q", &main]);
    hist.repo.write("other.txt", "2");
    hist.commit("2026-11-05T00:00:00Z");
    same(&hist);
    git(&[
        "merge",
        "-q",
        "-s",
        "ours",
        "--no-verify",
        "-m",
        "ours",
        "second",
    ]);
    same(&hist);
    // The files of the other side, by a merge in the other direction.
    git(&["checkout", "-q", "second"]);
    same(&hist);
    git(&[
        "merge",
        "-q",
        "--no-verify",
        "-X",
        "theirs",
        "-m",
        "back",
        &main,
    ]);
    same(&hist);
}

#[test]
fn a_renamed_file_and_a_history_that_is_written_again() {
    let hist = Hist::with_example("rust-module-files", "2026-11-01T00:00:00Z");
    add(&hist, LINES, "\npub fn more() {}\n");
    hist.commit("2026-11-02T00:00:00Z");
    same(&hist);
    hist.repo.git(&["mv", LINES, "src/billing/rows.rs"]);
    for path in ["src/billing/mod.rs", "src/billing.rs"] {
        if hist.root().join(path).is_file() {
            let text = hist.repo.read(path);
            hist.repo
                .write(path, &text.replace("mod lines", "mod rows"));
        }
    }
    hist.commit("2026-11-03T00:00:00Z");
    same(&hist);
    // The old `HEAD` is on no line of the new one: all is asked again.
    mark(&hist);
    hist.repo
        .git(&["commit", "-q", "--amend", "--no-verify", "-m", "again"]);
    assert_eq!(kept(&hist), Vec::<String>::new());
    same(&hist);
}

#[test]
fn work_that_is_not_committed_does_not_reach_the_cache() {
    let hist = Hist::with_example("rust-module-files", "2026-11-01T00:00:00Z");
    same(&hist);
    let lines = hist.repo.read(LINES);
    hist.repo.write(LINES, &lines.replace("//! ", "//! New: "));
    same(&hist);
    hist.commit("2026-11-02T00:00:00Z");
    add(&hist, LINES, "\npub fn more() {}\n");
    same(&hist);
}
