//! The speed tests (16b, "The speed tests"): each makes a tree of 1 000
//! files and runs the built binary on it with a time limit. They have
//! their own test binary, so that cargo runs them after the other test
//! binaries and never next to them, and they hold one lock, so that they
//! run one after the other inside it. Their time then measures the map,
//! not the load of other tests.

// The tests start the binary and git as a person does; only the code of
// the tool must start each program through `ikarita-exec` (16a).
#![allow(clippy::disallowed_types)]

use std::io::Write;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

#[allow(dead_code)]
#[path = "commands/harness.rs"]
mod harness;

use harness::{Ran, TestRepo};

mod speed {
    pub mod components;
    pub mod javascript;
    pub mod php;
    pub mod python;
    pub mod ruby;
}

/// The time limit of one map in the debug build, on any runner. It only
/// finds work that grows much faster than the files; the goal of 1 second
/// (D318) is measured with the release build (19a, "The speed"). The
/// slowest runner (macOS x86-64) takes at most 6.5 s (D496).
const LIMIT: Duration = Duration::from_secs(15);

/// The lock of the speed tests: a test holds it from the first file that
/// it writes to its last check, so no other speed test runs at that time.
static ALONE: Mutex<()> = Mutex::new(());

/// Takes the lock of the speed tests. A test that failed with the lock
/// does not stop the others.
fn alone() -> MutexGuard<'static, ()> {
    ALONE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Runs `map --json --dry-run` in the repository, writes its time on the
/// standard error of the test process (a log of CI shows it), and checks
/// that it ends with exit 0 within the limit.
fn map_in_time(repo: &TestRepo, name: &str) -> Ran {
    let start = Instant::now();
    let ran = repo.run(&["map", "--json", "--dry-run"]);
    let time = start.elapsed();
    let _ = writeln!(
        std::io::stderr().lock(),
        "speed: {name}: the map took {time:?}"
    );
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(time < LIMIT, "the map took {time:?}");
    ran
}
