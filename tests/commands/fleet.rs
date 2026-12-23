//! The limits of `example-fleet`: `ikarita map --dry-run` on it ends in
//! less than 5 seconds, the time of `cargo metadata` included (16b), and
//! its page is at most 465 KB (12g, "The size and the speed"; D162, D261, D330).

use std::fs;
use std::time::{Duration, Instant};

use super::harness::TestRepo;
use super::open_change::before_and_after;

const LIMIT: Duration = Duration::from_secs(5);

/// The largest page of `example-fleet`: 465 KB, 1 KB is 1000 bytes (12g,
/// D162, D261).
const PAGE_LIMIT: usize = 465_000;

fn check_page_size(page: &str) -> Result<(), String> {
    let size = page.len();
    if size > PAGE_LIMIT {
        return Err(format!(
            "the page of example-fleet is {size} bytes, more than {PAGE_LIMIT}"
        ));
    }
    Ok(())
}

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
fn the_page_of_example_fleet_is_at_most_465_kb() {
    let repo = before_and_after("example-fleet", true);
    let ran = repo.run(&["open", "--out", "../tmp/map.html", "--since", "HEAD~1"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    let page = fs::read_to_string(repo.folder().join("tmp/map.html")).expect("the page");
    check_page_size(&page).expect("the page size");
}

/// Make a page with the given byte counts for code and for data and HTML.
/// Each code block and the JSON value contain a character of two bytes.
fn page_with_sizes(code_bytes: usize, data_bytes: usize) -> String {
    let comment = "/*é*/";
    let style_padding = " ".repeat(code_bytes - 3 * comment.len());
    let start = format!(
        "<script>{comment}</script><style>{comment}{style_padding}</style>\
         <script type=\"application/json\">\"é\""
    );
    let end = format!("</script><script>{comment}</script>");
    let data_padding = " ".repeat(data_bytes - (start.len() + end.len() - code_bytes));
    format!("{start}{data_padding}{end}")
}

#[test]
fn the_page_size_check_has_two_limits_and_counts_three_code_blocks() {
    let page = page_with_sizes(1_000, 1_000);
    let cases = [
        ("code at the limit", page_with_sizes(180_000, 1_000), true),
        ("code one byte over", page_with_sizes(180_001, 1_000), false),
        ("data at the limit", page_with_sizes(1_000, 285_000), true),
        ("data one byte over", page_with_sizes(1_000, 285_001), false),
        ("three code blocks", page.clone(), true),
        (
            "two code blocks",
            page.replacen("<script>/*é*/</script>", "", 1),
            false,
        ),
        (
            "four code blocks",
            format!("{page}<script></script>"),
            false,
        ),
    ];
    let actual = cases
        .each_ref()
        .map(|(name, page, _)| (name, check_page_size(page).is_ok()));
    let expected = cases
        .each_ref()
        .map(|(name, _, within_limit)| (name, *within_limit));
    assert_eq!(actual, expected);
}
