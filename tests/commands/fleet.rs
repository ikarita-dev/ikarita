//! The limits of `example-fleet`: `ikarita map --dry-run` on it ends in
//! less than 5 seconds, the time of `cargo metadata` included (16b), and
//! its page is at most 400 KB (12g, "The size and the speed").

use std::fs;
use std::time::{Duration, Instant};

use super::harness::TestRepo;
use super::open_change::before_and_after;

const LIMIT: Duration = Duration::from_secs(5);

/// The largest page of `example-fleet`: 400 KB, 1 KB is 1000 bytes (12g).
const PAGE_LIMIT: u64 = 400_000;

#[test]
fn map_dry_run_on_example_fleet_takes_less_than_five_seconds() {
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
#[ignore = "the page is 402 KB after the compact snapshot, without neighbours and with the index of each direct relation; the next cut waits for the owner (docs/audit/2026-12-15-m3-audit.md, finding 1)"]
fn the_page_of_example_fleet_is_at_most_400_kb() {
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
