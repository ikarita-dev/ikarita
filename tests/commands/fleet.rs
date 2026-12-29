//! The limits of `example-fleet`: `ikarita map --dry-run` on it does not
//! hang, the read of each manifest included (16b), and the data and
//! the HTML of its page are at most 285 KB (12g, "The size and the speed";
//! D338).

use std::fs;
use std::time::{Duration, Instant};

use super::harness::TestRepo;
use super::open_change::before_and_after;

/// A guard against a run that hangs (D801). This test runs next to the
/// other tests of the commands, so a smaller limit measures the machine;
/// `tests/speed.rs` finds slower code.
const LIMIT: Duration = Duration::from_secs(60);

/// The largest page of `example-fleet` without its style and its script:
/// 285 KB, 1 KB is 1000 bytes (12g, D338). The limit of the code is a test
/// of the view crate (D336).
const DATA_LIMIT: usize = 285_000;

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
fn the_data_and_the_html_of_the_page_of_example_fleet_are_at_most_285_kb() {
    let repo = before_and_after("example-fleet", true);
    let ran = repo.run(&["open", "--out", "../tmp/map.html", "--since", "HEAD~1"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let page = fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page");
    let size = page.len() - code_bytes(&page);
    assert!(
        size <= DATA_LIMIT,
        "the data and the HTML of example-fleet are {size} bytes, more than {DATA_LIMIT}"
    );
}

/// The bytes of the inline style and of the three scripts. The block of the
/// data has a type, so it is no code.
fn code_bytes(page: &str) -> usize {
    let mut bytes = 0;
    let mut found = 0;
    for (open, close) in [
        ("<script>", "</script>"),
        ("<script type=\"text/plain\" id=\"later\">", "</script>"),
        ("<style>", "</style>"),
    ] {
        for (at, _) in page.match_indices(open) {
            let block = &page[at + open.len()..];
            bytes += block.find(close).expect("the end of a block");
            found += 1;
        }
    }
    assert_eq!(found, 4, "the ground, the style and the two scripts");
    bytes
}
