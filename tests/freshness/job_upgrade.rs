//! The CI job file of an older version at a raise (D343): a file that
//! the person did not change becomes the file of the tool, with the base
//! of the change; a changed file only gets the line of the version. The
//! same in the hook, in the commit and in the working folder.

use super::setup::{JOB, alpha_9_job, older_job, set_version, spec_job};
use super::support::Fresh;
use crate::harness::with_spec_version;

/// The example with its map and the older CI job file of 0.0.1,
/// committed with no hook.
fn older(changed: bool) -> Fresh {
    with_job(older_job("0.0.1"), changed)
}

/// The example with its map and the job file, committed with no hook.
fn with_job(mut job: String, changed: bool) -> Fresh {
    let fresh = Fresh::new();
    set_version(&fresh, "0.0.1");
    if changed {
        job = job.replace("timeout-minutes: 30", "timeout-minutes: 20");
    }
    fresh.repo.write(JOB, &job);
    fresh.git(&["commit", "-q", "--no-verify", "-a", "-m", "older"]);
    fresh
}

#[test]
fn map_writes_the_new_file_over_an_older_file_that_nobody_changed() {
    let fresh = older(false);
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    assert_eq!(with_spec_version(&fresh.repo.read(JOB)), spec_job(None));
}

#[test]
fn a_changed_older_file_only_gets_the_version() {
    let fresh = older(true);
    assert_eq!(fresh.tool(&["map"]).code, Some(0));
    let tool = env!("CARGO_PKG_VERSION");
    let expected = older_job(tool).replace("timeout-minutes: 30", "timeout-minutes: 20");
    assert_eq!(fresh.repo.read(JOB), expected);
}

#[test]
fn the_hook_puts_the_new_file_into_the_commit() {
    let fresh = older(false);
    fresh.add_module("alpha");
    fresh.commit("alpha");
    let committed = fresh.git(&["show", &format!("HEAD:{JOB}")]);
    assert_eq!(with_spec_version(&committed), spec_job(None));
    assert_eq!(fresh.status(), "");
    // A commit of paths: the real index gets the file of the commit.
    let fresh = older(false);
    fresh.add_module("beta");
    fresh.git(&["add", "-A"]);
    fresh.git(&["commit", "-q", "-m", "beta", "--", "src"]);
    let committed = fresh.git(&["show", &format!("HEAD:{JOB}")]);
    assert_eq!(with_spec_version(&committed), spec_job(None));
    assert_eq!(fresh.status(), "");
}

#[test]
fn a_job_file_of_alpha_9_that_nobody_changed_gets_the_new_first_line() {
    // 23a: an unchanged job file of 0.1.0-alpha.9 gets the new text at the
    // raise; the last line of map names it (D357).
    let fresh = with_job(alpha_9_job("0.0.1"), false);
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0));
    assert_eq!(with_spec_version(&fresh.repo.read(JOB)), spec_job(None));
    assert!(
        ran.stdout
            .ends_with("  git add docs/ikarita .github/workflows/ikarita.yml\n  git commit -m \"Update the ikarita map\"\n"),
        "{}",
        ran.stdout
    );
}

#[test]
fn the_last_line_of_map_names_the_job_file_when_only_its_version_changed() {
    // D357: the file of the tool only gets the line of the version.
    let fresh = with_job(spec_job(None).replace("\"0.1.0\"", "\"0.0.1\""), false);
    let ran = fresh.tool(&["map"]);
    assert_eq!(ran.code, Some(0));
    assert_eq!(with_spec_version(&fresh.repo.read(JOB)), spec_job(None));
    assert!(
        ran.stdout
            .ends_with("  git add docs/ikarita .github/workflows/ikarita.yml\n  git commit -m \"Update the ikarita map\"\n"),
        "{}",
        ran.stdout
    );
}
