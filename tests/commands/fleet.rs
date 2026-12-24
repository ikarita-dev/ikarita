//! The limits of `example-fleet`: `ikarita map --dry-run` on it ends in
//! less than 5 seconds, the time of `cargo metadata` included (16b), and
//! its page has at most 285 KB of data and HTML and 180 KB of style and
//! script (12g, "The size and the speed"; D336, D338).

use std::fs;
use std::time::{Duration, Instant};

use super::harness::TestRepo;
use super::open_change::before_and_after;

const LIMIT: Duration = Duration::from_secs(5);

/// The data and HTML of the page of `example-fleet` (12g, D338).
const DATA_LIMIT: usize = 285_000;
/// The style and the script of the page (12g, D336).
const CODE_LIMIT: usize = 180_000;

/// The bytes of the inline code and of the data and HTML. Each opening
/// tag can have attributes, as in the browser test. The code has three
/// blocks: the script of the ground, the style and the main script.
fn page_sizes(page: &str) -> Result<(usize, usize), String> {
    let mut code_bytes = 0;
    let mut blocks = 0;
    let mut rest = page;
    while let Some((_, after_open)) = rest.split_once('<') {
        rest = after_open;
        let (after_name, close) = if let Some(after_name) = after_open.strip_prefix("script") {
            (after_name, "</script>")
        } else if let Some(after_name) = after_open.strip_prefix("style") {
            (after_name, "</style>")
        } else {
            continue;
        };
        if !after_name.starts_with('>') && !after_name.starts_with(char::is_whitespace) {
            continue;
        }
        let (attributes, body) = after_name
            .split_once('>')
            .ok_or("the end of an opening tag")?;
        let (content, after_block) = body.split_once(close).ok_or("the end of a block")?;
        rest = after_block;
        if !attributes.contains("application/json") {
            code_bytes += content.len();
            blocks += 1;
        }
    }
    if blocks != 3 {
        return Err(format!("the page has {blocks} code blocks, expected 3"));
    }
    Ok((code_bytes, page.len() - code_bytes))
}

fn check_page_size(page: &str) -> Result<(), String> {
    let (code, data) = page_sizes(page)?;
    if code > CODE_LIMIT {
        return Err(format!(
            "the style and the script of the page of example-fleet have {code} bytes, more than {CODE_LIMIT}"
        ));
    }
    if data > DATA_LIMIT {
        return Err(format!(
            "the data and the HTML of the page of example-fleet have {data} bytes, more than {DATA_LIMIT}"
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
fn the_page_of_example_fleet_is_within_the_code_and_data_limits() {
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
