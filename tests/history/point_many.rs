//! The default rule with many looks (13a, "The default rule"; audit of
//! M3, finding 5): the newest look at an ancestor of `HEAD` is found with
//! a fixed number of git calls, whatever the number of looks.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use ikarita::history::looks::render_looks;
use ikarita::history::{Case, History, Look};
use ikarita::repository::Repository;

use crate::executable::write_executable;
use crate::history::support::{Hist, VERSION};

/// 2026-12-10T08:00:00Z.
const TIME: i64 = 1_796_889_600;

/// The most git calls of the default rule with looks: the call of
/// `HEAD`, the calls that find the ancestors among the looks, and the
/// author time of the chosen look.
const MOST_CALLS: usize = 6;

/// The `git` of the `PATH` of the process.
fn real_git() -> PathBuf {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .map(|folder| folder.join("git"))
        .find(|git| git.is_file())
        .expect("git on the PATH")
}

/// The environment of the test with a `git` first on the `PATH` that
/// writes one line to `log` for each call, then runs the real git.
fn counting_env(hist: &Hist, log: &Path) -> Vec<(OsString, OsString)> {
    let folder = hist.repo.folder().join("counting");
    fs::create_dir_all(&folder).expect("a folder");
    let script = format!(
        "#!/bin/sh\necho \"$*\" >> '{}'\nexec '{}' \"$@\"\n",
        log.display(),
        real_git().display()
    );
    write_executable(&folder.join("git"), script);
    let mut path = folder.into_os_string();
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    hist.env()
        .into_iter()
        .filter(|(key, _)| key != "PATH")
        .chain([(OsString::from("PATH"), path)])
        .collect()
}

/// `count` commits of a branch from `from` that `HEAD` never reaches.
fn side_commits(hist: &Hist, from: &str, count: usize) -> Vec<String> {
    let tree = hist.rev(&format!("{from}^{{tree}}"));
    let mut parent = from.to_owned();
    let mut commits = Vec::new();
    for number in 0..count {
        let message = format!("side {number}");
        let commit = hist
            .repo
            .git(&["commit-tree", &tree, "-p", &parent, "-m", &message]);
        parent = commit.trim().to_owned();
        commits.push(parent.clone());
    }
    commits
}

/// 200 looks: the newest at `HEAD` (skipped), then 140 commits that are
/// gone and 40 commits of another branch, then the chosen look, then more
/// commits of the other branch and an older look at an ancestor.
#[test]
fn with_200_looks_the_newest_ancestor_and_a_fixed_number_of_git_calls() {
    let hist = Hist::with_example("rust-one-crate", "2026-11-01T00:00:00Z");
    let first = hist.rev("HEAD");
    hist.repo.write("src/a.rs", "//! A change.\n");
    let chosen = hist.commit("2026-11-02T00:00:00Z");
    let side = side_commits(&hist, &first, 57);
    hist.repo.write("src/b.rs", "//! A change.\n");
    let head = hist.commit("2026-11-03T00:00:00Z");
    let mut commits = vec![first.clone()];
    commits.extend(side[40..].iter().cloned());
    commits.push(chosen.clone());
    commits.extend(side[..40].iter().cloned());
    commits.extend((1..=140).map(|number| format!("{number:040x}")));
    commits.push(head);
    assert_eq!(commits.len(), 200);
    let looks: Vec<Look> = commits
        .into_iter()
        .zip(0..)
        .map(|(commit, number)| Look {
            commit,
            time: TIME + number,
        })
        .collect();
    fs::create_dir_all(hist.tool_folder()).expect("a folder");
    fs::write(hist.tool_folder().join("looks"), render_looks(&looks)).expect("the looks");

    let log = hist.repo.folder().join("git-calls");
    let env = counting_env(&hist, &log);
    let repository = Repository::open(hist.root(), &env).expect("a repository");
    let history = History::new(&repository, &env, VERSION).expect("a history");
    let _ = fs::remove_file(&log);
    let point = history.compared_point(None).expect("a compared point");
    assert_eq!(point.case, Case::Look);
    assert_eq!(point.commit.as_deref(), Some(chosen.as_str()));
    assert_eq!(point.time, Some(TIME + 18));
    let calls = fs::read_to_string(&log).unwrap_or_default();
    assert!(calls.lines().count() <= MOST_CALLS, "{calls}");

    // With the chosen look gone from the file, the older look at an
    // ancestor is the compared point.
    let without: Vec<Look> = looks
        .into_iter()
        .filter(|look| look.commit != chosen)
        .collect();
    fs::write(hist.tool_folder().join("looks"), render_looks(&without)).expect("the looks");
    let point = history.compared_point(None).expect("a compared point");
    assert_eq!(point.commit.as_deref(), Some(first.as_str()));
    assert_eq!(point.time, Some(TIME));
}
