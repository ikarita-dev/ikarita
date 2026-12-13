//! The time of `example-fleet` (16b): `ikarita map --dry-run` on it ends
//! in less than 5 seconds, the time of `cargo metadata` included.

use std::time::{Duration, Instant};

use super::harness::TestRepo;

const LIMIT: Duration = Duration::from_secs(5);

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
