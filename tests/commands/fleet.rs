//! The limits of `example-fleet`: `ikarita map --dry-run` on it does not
//! hang, the time of `cargo metadata` included (16b), and its page is at
//! most 465 KB (12g, "The size and the speed"; D162, D261, D330).

use std::fs;
use std::time::{Duration, Instant};

use super::harness::TestRepo;
use super::open_change::before_and_after;

/// A guard against a run that hangs (D801). This test runs next to the
/// other tests of the commands, so a smaller limit measures the machine;
/// `tests/speed.rs` finds slower code.
const LIMIT: Duration = Duration::from_secs(60);

/// The largest page of `example-fleet`: 465 KB, 1 KB is 1000 bytes (12g,
/// D162, D261).
const PAGE_LIMIT: u64 = 465_000;

#[test]
fn map_dry_run_on_example_fleet_ends_in_time() {
    let repo = TestRepo::with_example("example-fleet");
    let started = Instant::now();
    let ran = repo.run(&["map", "--dry-run"]);
    let took = started.elapsed();
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(
        took < LIMIT,
        "ikarita map --dry-run on example-fleet took {took:?}"
    );
}

/// The page of `open --out`, with `example-fleet-before` as the compared
/// point, so that the page also holds the change data (12g, "The
/// automatic check of the page").
#[test]
fn the_page_of_example_fleet_is_at_most_465_kb() {
    let repo = before_and_after("example-fleet", true);
    let ran = repo.run(&["open", "--out", "../tmp/map.html", "--since", "HEAD~1"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let size = fs::metadata(repo.folder().join("tmp/map.html"))
        .expect("the page")
        .len();
    assert!(
        size <= PAGE_LIMIT,
        "the page of example-fleet is {size} bytes, more than {PAGE_LIMIT}"
    );
}
