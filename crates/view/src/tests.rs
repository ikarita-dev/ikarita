//! The view (12a, 12g, 16a): each file is listed one time, the files keep
//! the safety rules of the page, and the local page has everything inline
//! in the order of 12a, with no reference to the network.

use std::fs;
use std::path::Path;

use ikarita_model::{FORMAT, NAME};

use super::{local_page, script, script_files, style, style_files};

fn files_in(folder: &str) -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("files")
        .join(folder);
    let mut names: Vec<String> = fs::read_dir(path)
        .expect("the folder")
        .flatten()
        .map(|entry| format!("{folder}/{}", entry.file_name().to_string_lossy()))
        .collect();
    names.sort();
    names
}

fn read(path: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("files")
            .join(path),
    )
    .expect("a view file")
}

#[test]
fn each_file_of_the_style_and_the_script_is_listed_one_time() {
    for (folder, listed) in [("css", style_files()), ("js", script_files())] {
        let mut listed: Vec<String> = listed.iter().map(|name| (*name).to_owned()).collect();
        listed.sort();
        let count = listed.len();
        listed.dedup();
        assert_eq!(
            listed.len(),
            count,
            "a file is listed two times in {folder}"
        );
        assert_eq!(listed, files_in(folder), "{folder}");
    }
}

#[test]
fn each_view_file_has_at_most_350_lines() {
    let mut all = files_in("css");
    all.extend(files_in("js"));
    all.extend(["view.html".to_owned(), "ground.js".to_owned()]);
    for path in all {
        assert!(read(&path).lines().count() <= 350, "{path}");
    }
}

/// The text of the page without the licence line, which names the
/// address of the repository of the tool as text.
fn page() -> String {
    let snapshot = format!(
        "{{\n  \"snapshot\": 1,\n  \"label\": \"</script><script>alert(1)</script> {{{{NAME}}}}\",\n  \"format\": {FORMAT}\n}}\n"
    );
    local_page("0.1.0", &snapshot)
}

#[test]
fn the_script_never_writes_html_and_never_sets_a_style_attribute() {
    let code = format!("{}{}", script("0.1.0"), read("view.html"));
    for forbidden in [
        "innerHTML",
        "outerHTML",
        "insertAdjacentHTML",
        "document.write",
        "setAttribute('style'",
        "setAttribute(\"style\"",
        "style=",
        "cssText",
        "eval(",
        "new Function",
    ] {
        assert!(!code.contains(forbidden), "the view uses {forbidden}");
    }
}

#[test]
fn the_page_holds_everything_and_uses_no_network() {
    let page = page();
    let lower = page.to_ascii_lowercase();
    for forbidden in [
        " src=",
        " href=\"http",
        "<link",
        "url(",
        "@import",
        "fetch(",
        "xmlhttprequest",
        "websocket",
        "eventsource",
        "sendbeacon",
        "import(",
        "@font-face",
    ] {
        assert!(!lower.contains(forbidden), "the page has {forbidden}");
    }
    // The only addresses: the repository of the tool in the licence line,
    // and the namespace of SVG, which is a name and is never loaded.
    let licence = page.lines().nth(1).expect("the licence line");
    let rest = page.replacen(licence, "", 1);
    let addresses: Vec<&str> = rest
        .match_indices("http")
        .map(|(at, _)| &rest[at..(at + 26).min(rest.len())])
        .collect();
    assert!(
        addresses
            .iter()
            .all(|text| text.starts_with("http://www.w3.org/2000/svg")),
        "{addresses:?}"
    );
}

#[test]
fn the_order_of_the_file_follows_12a() {
    let page = page();
    let mut lines = page.lines();
    assert_eq!(lines.next(), Some("<!doctype html>"));
    assert_eq!(
        lines.next(),
        Some(
            format!(
                "<!-- {NAME} 0.1.0 (https://github.com/{NAME}-dev/{NAME}) wrote this page. Its script and its style have the licence MIT OR Apache-2.0. The map in it belongs to the owner of the repository. -->"
            )
            .as_str()
        )
    );
    assert_eq!(lines.next(), Some("<html lang=\"en\" data-ground=\"ink\">"));
    let at = |text: &str| page.find(text).unwrap_or_else(|| panic!("no {text}"));
    let ground = format!(
        "<script>try {{ if (localStorage.getItem('{NAME}.ground') === 'paper') document.documentElement.dataset.ground = 'paper'; }} catch (e) {{}}</script>"
    );
    assert!(at("<meta charset=\"utf-8\">") < at(&format!("<title>{NAME}</title>")));
    assert!(at(&format!("<title>{NAME}</title>")) < at(&ground));
    assert!(at(&ground) < at("<style>"));
    assert!(at("<style>") < at("</head>"));
    assert!(at("<body>\n<noscript>This page needs JavaScript to draw the map.</noscript>") > 0);
    let data = at(&format!(
        "<script type=\"application/json\" id=\"{NAME}-data\">"
    ));
    assert!(at("<header class=\"bar\">") < data);
    assert!(data < at("<script>\n\"use strict\";\n(function () {"));
    assert_eq!(page.matches("<script").count(), 3);
    assert_eq!(page.matches("<style").count(), 1);
    let without_data = page.replace("{{NAME}}\",", "");
    assert!(!without_data.contains("{{"), "a token stays");
}

#[test]
fn no_text_of_the_data_ends_its_block_or_becomes_a_token() {
    let page = page();
    assert!(page.contains("\\u003c/script>\\u003cscript>alert(1)\\u003c/script> {{NAME}}"));
    assert_eq!(page.matches("</script>").count(), 3);
    assert!(!style("0.1.0").contains("</style"));
    assert!(!script("0.1.0").contains("</script"));
    assert!(!script("0.1.0").contains("<!--"));
}

#[test]
fn the_script_knows_the_versions_of_the_documents() {
    let code = script("0.1.0");
    assert!(code.contains("const SNAPSHOT_VERSION = 1;"));
    assert!(code.contains(&format!("const MAP_FORMAT = {FORMAT};")));
}

#[test]
fn each_colour_is_a_token_of_the_grounds() {
    // 12g: no colour value outside the tokens of the two grounds.
    let grounds = read("css/grounds.css");
    let mut rest = style("0.1.0").replacen(&grounds, "", 1);
    rest.push_str(&script("0.1.0"));
    for pattern in ["#", "rgb(", "rgba(", "hsl("] {
        for (at, _) in rest.match_indices(pattern) {
            let around = &rest[at.saturating_sub(20)..(at + 12).min(rest.len())];
            let colour = pattern != "#"
                || rest[at + 1..]
                    .chars()
                    .take(3)
                    .all(|c| c.is_ascii_hexdigit());
            let in_code = around.contains("getElementById") || around.contains("querySelector");
            assert!(!colour || in_code, "a colour outside the tokens: {around}");
        }
    }
}
