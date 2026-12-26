//! The index after the hook: a raise of the version never stages an
//! unstaged edit of the CI job file (11c), and a failure after the
//! replacement of a commit says so and names its repair (11a).

use std::fs;

use super::setup::{JOB, job_version, set_version};
use super::support::{Fresh, line_with, write_script};

const EDIT: &str = "# my unfinished edit, not staged\n";

/// The map and the CI job file of an older tool, committed with no hook.
pub fn older(fresh: &Fresh) {
    set_version(fresh, "0.0.1");
    let job = fresh.repo.read(JOB).replace(
        &job_version(&fresh.repo.read(JOB)),
        "IKARITA_VERSION: \"0.0.1\"",
    );
    fresh.repo.write(JOB, &job);
    fresh.git(&["commit", "-q", "--no-verify", "-a", "-m", "older"]);
}

/// Adds an unstaged line to the CI job file.
fn unstaged_edit(fresh: &Fresh) {
    let text = fresh.repo.read(JOB);
    fresh.repo.write(JOB, &format!("{text}{EDIT}"));
}

/// The commit has the raised CI job file without the edit; the working
/// folder has the raised file with the edit, which stays unstaged.
fn raised_without_the_edit(fresh: &Fresh) {
    let tool = format!("IKARITA_VERSION: \"{}\"", env!("CARGO_PKG_VERSION"));
    let committed = fresh.git(&["show", &format!("HEAD:{JOB}")]);
    assert_eq!(job_version(&committed), tool);
    assert!(!committed.contains(EDIT), "{committed}");
    let working = fresh.repo.read(JOB);
    assert_eq!(job_version(&working), tool);
    assert_eq!(working, format!("{committed}{EDIT}"));
    assert_eq!(fresh.status(), format!(" M {JOB}\n"));
    assert!(fresh.right("HEAD"));
}

#[test]
fn a_raise_in_pre_commit_keeps_an_unstaged_edit_of_the_ci_job_file_unstaged() {
    let fresh = Fresh::new();
    older(&fresh);
    unstaged_edit(&fresh);
    fresh.add_module("alpha");
    fresh.git(&["add", "src"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "alpha"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    line_with(&ran.stderr, "now has the version");
    raised_without_the_edit(&fresh);
}

#[test]
fn a_raise_in_a_commit_of_paths_keeps_the_edit_and_repairs_the_real_index() {
    let fresh = Fresh::new();
    older(&fresh);
    unstaged_edit(&fresh);
    fresh.add_module("alpha");
    fresh.git(&["add", "src"]);
    let ran = fresh.git_ran(&["commit", "-q", "-m", "alpha", "--", "src"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    raised_without_the_edit(&fresh);
}

#[test]
fn a_raise_in_a_replaced_cherry_pick_keeps_the_edit_unstaged() {
    let fresh = Fresh::new();
    older(&fresh);
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "--no-verify", "-m", "alpha"]);
    fresh.git(&["checkout", "-q", "main"]);
    fresh.add_bin_module("beta");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "--no-verify", "-m", "beta"]);
    unstaged_edit(&fresh);
    let ran = fresh.git_ran(&["cherry-pick", "side"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    line_with(&ran.stderr, "was added to the commit");
    raised_without_the_edit(&fresh);
}

#[test]
fn a_raise_in_a_replaced_merge_keeps_the_edit_unstaged() {
    let fresh = Fresh::new();
    older(&fresh);
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.add_module("alpha");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "--no-verify", "-m", "alpha"]);
    fresh.git(&["checkout", "-q", "main"]);
    fresh.add_bin_module("beta");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "--no-verify", "-m", "beta"]);
    unstaged_edit(&fresh);
    let ran = fresh.git_ran(&["merge", "-q", "--no-edit", "side"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    line_with(&ran.stderr, "was added to the commit");
    raised_without_the_edit(&fresh);
}

#[test]
fn a_failure_after_the_replacement_says_so_and_names_the_repair() {
    let fresh = Fresh::new();
    fresh.git(&["checkout", "-q", "-b", "side"]);
    fresh.add_module("alpha");
    fresh.commit("alpha");
    fresh.git(&["checkout", "-q", "main"]);
    fresh.add_bin_module("beta");
    fresh.commit("beta");
    // Just after the update of HEAD by ikarita, something holds the lock
    // of the index.
    let lock = fresh.root().join(".git/index.lock");
    write_script(
        &fresh.root().join(".git/hooks/reference-transaction"),
        &format!(
            "[ \"$1\" = committed ] || exit 0\ncase \"$(git reflog -1 --format=%gs HEAD)\" in ikarita:*) : > '{}' ;; esac",
            lock.display()
        ),
    );
    let ran = fresh.git_ran(&["cherry-pick", "side"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    line_with(&ran.stderr, "was added to the commit");
    let head = fresh.rev("HEAD");
    let line = line_with(&ran.stderr, "the index still has the old map");
    assert!(
        line.starts_with(&format!(
            "ikarita: the commit {} has the map, but the index still has the old map: \"git add\" failed: ",
            &head[..7]
        )),
        "{line}"
    );
    assert!(
        line.ends_with("File exists. Run \"git reset -q -- docs/ikarita\"."),
        "{line}"
    );
    assert!(!line.contains(".."), "{line}");
    assert!(!ran.stderr.contains("was not updated"), "{}", ran.stderr);
    assert!(fresh.right("HEAD"));
    fs::remove_file(&lock).expect("the lock");
    fs::remove_file(fresh.root().join(".git/hooks/reference-transaction")).expect("the hook");
    fresh.git(&["reset", "-q", "--", "docs/ikarita"]);
    assert_eq!(fresh.status(), "");
}
