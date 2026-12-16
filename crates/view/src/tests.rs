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
    // The one fetch of the view is the one of a shared page (14e, step 4):
    // it runs only in the view of the share service, which has no data
    // block, and the content policy of the local page has no
    // `connect-src`, so a local page can never send it.
    let shared_fetch = "await fetch(`${SHARES_ROUTE}${id}`";
    assert_eq!(page.matches("fetch(").count(), 1);
    assert!(page.contains(shared_fetch));
    let page = page.replace(shared_fetch, "");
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
    // the namespace of SVG, which is a name and is never loaded, and the
    // pattern of a link to the code. The word `http-equiv` of the content
    // policy is not an address.
    let licence = page.lines().nth(1).expect("the licence line");
    let rest = page.replacen(licence, "", 1).replace("http-equiv=", "");
    let addresses: Vec<&str> = rest
        .match_indices("http")
        .map(|(at, _)| &rest[at..(at + 26).min(rest.len())])
        .collect();
    // The check of the base addresses of the links to the code (12e) is a
    // pattern, never loaded.
    assert!(
        addresses.iter().all(|text| {
            text.starts_with("http://www.w3.org/2000/svg")
                || text.starts_with("https:\\/\\/github\\.com")
        }),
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
    assert!(code.contains("const SNAPSHOT_VERSION = 2;"));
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

#[test]
fn the_bar_has_the_view_tabs_and_the_stage_has_the_legend_panel() {
    // 12a, "The bar"; 12f, "Accessibility"; 12c, "The legend panel".
    let html = read("view.html");
    for text in [
        "role=\"tablist\" aria-label=\"View\"",
        "role=\"tab\" data-view=\"structure\" aria-selected=\"true\" title=\"What the architecture is now\">Structure</button>",
        "role=\"tab\" data-view=\"change\" aria-selected=\"false\" title=\"What changed\">Change</button>",
        "role=\"tab\" data-view=\"impact\" aria-selected=\"false\" title=\"What a part uses and what uses it\">Impact</button>",
        "id=\"legend\" role=\"dialog\" aria-label=\"Legend\" hidden",
    ] {
        assert!(html.contains(text), "view.html has no {text}");
    }
    assert!(html.find("id=\"path\"") < html.find("role=\"tablist\""));
    assert!(html.find("role=\"tablist\"") < html.find("id=\"ground\""));
}

#[test]
fn the_script_has_the_words_of_the_marks_the_summary_and_the_compared_point() {
    let code = script("0.1.0");
    for words in [
        // 12c, "The marks".
        "'+ new'",
        "'~ changed'",
        "'~ changed inside'",
        "'− removed'",
        "'! may be affected'",
        "'description not updated'",
        "'▲ used by'",
        "'▼ uses'",
        // 12c, "The change view" and "The impact view".
        "'The parts at this level, by mark'",
        "'Select a part to see what it uses and what uses it.'",
        // 13a, "The words".
        "your last look on ",
        "the parent of HEAD. No earlier look at an older commit of this branch.",
        " (--since ",
        "'Nothing to compare: HEAD is the first commit.'",
        "'Nothing to compare: the parent of HEAD is not in this clone (a shallow clone).'",
        "'Nothing to compare: the repository has no commit yet.'",
        "No change to show: the map of ",
        " could not be made. ",
        "' The map of now includes changes that are not committed.'",
        // 12c, "The legend panel" and "The legend of each view".
        "'Marks in this view'",
        "'This map'",
        "'The map did not look for'",
        "'The open part: a frame around its parts, with its box at the top-left corner. Its related parts outside are outside the frame.'",
        "'A related part that is outside the open part.'",
        "'An exact relation: \"A uses B\". The arrow is at the part that is used.'",
        "'An approximate relation, from a parse of a `use` line or a path in Rust code.'",
        "'~ changed, or a part inside it changed'",
        "'! may be affected: it directly uses a changed part, or it is a data store that a changed part uses'",
        "'The part changed, and its description did not.'",
        "'a new relation: a \"+\" sign on the line'",
        "'a removed relation: a \"−\" sign, and the line is dashed'",
        "'a relation that did not change: quieter in this view'",
        "'▲ used by, direct: it uses the selected part'",
        "'▲ used by, indirect: through other parts'",
        "'▼ uses, direct: the selected part uses it'",
        "'▼ uses, indirect: through other parts'",
    ] {
        assert!(code.contains(words), "the script has no {words}");
    }
}

/// 12b, "Where a line meets a box": the words of a mark are in the flow of
/// the text of the box (line 1, and the line under the description), never
/// placed on a border, and the text is exactly the box; so no line and no
/// arrow head is under a word (the places test the zones of these words).
#[test]
fn the_words_of_a_mark_are_inside_the_box() {
    let style = read("css/marks.css");
    let start = style.find(".mark-word, .stale-word {").expect("the words");
    let block = &style[start..start + style[start..].find('}').expect("the end")];
    for forbidden in ["position", "top:", "bottom:", "left:"] {
        assert!(
            !block.contains(forbidden),
            "a word of a mark has {forbidden}"
        );
    }
    let code = read("js/box.js");
    assert!(code.contains("element('div', 'l1', [\n      markWord('mark-word'),"));
    assert!(code.contains("lines.push(markWord('stale-word'));"));
    assert!(code.contains("svgElement('foreignObject', { x: 0, y: 0, width: w, height: h })"));
    assert!(!read("css/boxes.css").contains("margin: 13px"));
}

/// 12b, "The fit" (D171): the picture fits again when the window changes
/// its size while it is at its automatic fit, never only because the
/// stage changes (the note shows or goes away); then the camera keeps its
/// scale and the place of the picture.
#[test]
fn only_a_new_size_of_the_window_fits_the_picture_again() {
    let main = read("js/main.js");
    assert!(main.contains("window.addEventListener('resize', () => {\n    if (camera.isAutomatic() || pendingFit) fit();"));
    assert!(main.contains("if (level || (view && camera.isAutomatic())) fit();"));
    assert!(main.contains("new ResizeObserver(() => camera.follow()).observe(stage);"));
    assert!(!main.contains("ResizeObserver(() => camera.fit())"));
    let camera = read("js/camera.js");
    assert!(camera.contains("function follow() {"));
    assert!(camera.contains("    if (after) after();\n    automatic = true;"));
}

/// 12b, "The fit" and "Showing a box": with the small card, the fit uses
/// only the free width at the left of the card, for each level, and a
/// box that must show comes into that free width, never under the card.
#[test]
fn the_fit_and_the_move_to_a_box_use_the_width_that_the_card_leaves() {
    let camera = read("js/camera.js");
    assert!(
        !camera.contains("0.85"),
        "a large level keeps the full width"
    );
    assert!(camera.contains("const free = cw - c;"));
    assert!(camera.contains("const k = Math.max(fitOf(free - 16), 0.01);"));
    assert!(camera.contains("function revealBox(stage, box, camera, room) {"));
    let main = read("js/main.js");
    assert!(main.contains("revealBox(stage, box, camera, card.room())"));
    assert!(!main.contains("revealBox(stage, box, camera);"));
}
