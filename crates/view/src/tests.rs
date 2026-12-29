//! The view (12a, 12g, 16a): each file is listed one time, the files keep
//! the safety rules of the page, and the local page has everything inline
//! in the order of 12a, with no reference to the network.

use std::fs;
use std::path::Path;

use ikarita_model::{FORMAT, NAME};

use super::later::{ALL_AT_START, BLOCK};

use super::{Mode, all_scripts, local_page, script, script_files, style, style_files};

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
    for (folder, listed) in [("css", style_files().to_vec()), ("js", script_files())] {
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
    all.extend(files_in("served"));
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
    local_page("0.1.0", &snapshot, None, None)
}

/// The text of each file that only the local server sends.
fn served_files() -> String {
    crate::served::files("0.1.0")
        .into_iter()
        .map(|file| file.text)
        .collect()
}

#[test]
fn the_script_never_writes_html_and_never_sets_a_style_attribute() {
    let code = format!(
        "{}{}{}",
        all_scripts("0.1.0"),
        read("view.html"),
        served_files()
    );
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
    // The view has two fetches, and this page of `open --out` holds
    // neither (D335). The one of a shared page (14e, step 4) is only in the
    // view of the share service. The one of the button Share (D192) is
    // only in a page of the mode `local`; it runs only after a click, and
    // the content policy of that page allows only its share service, or,
    // for the page of the local server, only that server (D349).
    let shared_fetch = "await fetch(`${SHARES_ROUTE}${id}`";
    let send_fetch = "await fetch(url, {";
    assert!(!page.contains("connect-src"));
    let local = local_page("0.1.0", "{}", Some("https://share.example"), None);
    assert_eq!(local.matches("fetch(").count(), 1);
    assert!(local.contains(send_fetch) && !local.contains(shared_fetch));
    let shared = script("0.1.0", Mode::Shared);
    assert_eq!(shared.matches("fetch(").count(), 1);
    assert!(shared.contains(shared_fetch) && !shared.contains(send_fetch));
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
                // The default service, compared in the command of the
                // fallback of Share (D192); never loaded.
                || text.starts_with(&format!("https://{NAME}.dev' ?"))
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
        "<script>try {{ if (localStorage.getItem('{NAME}.ground') === 'paper') document.documentElement.dataset.ground = 'paper'; }} catch (e) {{}}\n\n// A frame of this name has its own bar around it (12b).\nif (window.self !== window.top && window.name === 'bare-map') document.documentElement.classList.add('bare-map');</script>"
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
    // The later code is there before the script that starts it.
    let later = at(&format!("{BLOCK}\n\"use strict\";\n"));
    assert!(data < later);
    assert!(later < at(&format!("<script>\n{ALL_AT_START}\n\"use strict\";\n")));
    assert_eq!(page.matches("<script").count(), 4);
    assert_eq!(page.matches("<style").count(), 1);
    let without_data = page.replace("{{NAME}}\",", "");
    assert!(!without_data.contains("{{"), "a token stays");
}

#[test]
fn no_text_of_the_data_ends_its_block_or_becomes_a_token() {
    let page = page();
    assert!(page.contains("\\u003c/script>\\u003cscript>alert(1)\\u003c/script> {{NAME}}"));
    assert_eq!(page.matches("</script>").count(), 4);
    assert!(!style("0.1.0").contains("</style"));
    assert!(!all_scripts("0.1.0").contains("</script"));
    assert!(!all_scripts("0.1.0").contains("<!--"));
}

#[test]
fn the_script_knows_the_versions_of_the_documents() {
    let code = script("0.1.0", Mode::File);
    assert!(code.contains("const SNAPSHOT_VERSION = 21;"));
    assert!(code.contains(&format!("const MAP_FORMAT = {FORMAT};")));
}

#[test]
fn each_colour_is_a_token_of_the_grounds() {
    // 12g: no colour value outside the tokens of the two grounds.
    let grounds = super::comments::style(&read("css/grounds.css"));
    let mut rest = style("0.1.0").replacen(&grounds, "", 1);
    rest.push_str(&all_scripts("0.1.0"));
    rest.push_str(&served_files());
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
    assert!(code.contains("div('l1', kindAndOutputs(part))"));
    let paint = read("js/paint.js");
    assert!(paint.contains("else pick(box, '.l1').prepend(word);"));
    // Not only a part with code: a database can have a description too.
    assert!(paint.contains("pick(box, '.flow div.label, .summary') || pick(box, '.text')"));
    assert!(read("js/level.js").contains(
        "svgNode('foreignObject', { x: 0, y: 0, width: place.width, height: place.height }"
    ));
    assert!(!read("css/boxes.css").contains("margin: 13px"));
}

/// 12b, "The fit" (D171, D326, D331): the picture fits again when the
/// window changes its size, or the card opens or closes, while it is at its
/// automatic fit, never only because the stage changes (the note shows or
/// goes away); then the camera keeps its scale and the place of the
/// picture.
#[test]
fn only_a_new_size_of_the_window_fits_the_picture_again() {
    let main = read("js/main.js");
    assert!(main.contains(
        "on(window, 'resize', () => {\n    if (camera.isAutomatic() || pendingFit) fit();"
    ));
    // D326, D331: a card that opens or closes at the automatic fit fits
    // again, with the same zoom.
    assert!(main.contains(
        "if (level || other || (view && camera.isAutomatic()) || camera.roomChanged()) fit();"
    ));
    assert!(read("js/camera.js").contains("roomChanged: () => automatic && fitRoom !== room(),"));
    assert!(main.contains("new ResizeObserver(() => camera.follow()).observe(stage);"));
    assert!(!main.contains("ResizeObserver(() => camera.fit())"));
    let camera = read("js/camera.js");
    assert!(camera.contains("function follow() {"));
    assert!(camera.contains("    if (after) after();\n    automatic = true;"));
}

/// 12b, "The fit" and "Showing a box" (D331): the card never changes
/// the zoom; the fit uses the full width, a picture narrower than the
/// free width is centred at the left of the card, and a box that must
/// show comes into that free width, never under the card. The head of
/// the frame stays at the left side of the stage.
#[test]
fn the_card_keeps_the_zoom_and_the_move_to_a_box_uses_the_width_that_the_card_leaves() {
    let camera = read("js/camera.js");
    assert!(
        !camera.contains("0.85"),
        "a large level keeps the full width"
    );
    assert!(
        camera.contains("const scale = (width, height) => Math.max(Math.min((width - 16) / W, height / H, LARGEST_FIT), 0.01);")
    );
    // The full width, but for the way of an address (D854), which has its
    // own function and shows each lit part (D1000), and for
    // the list of the changes, which stands beside the picture.
    assert!(camera.contains(
        "    else if (!camera.place?.(cw, ah)) {\n      const k = scale(beside ? cw - fitRoom : cw, ah);\n      camera.k = k;"
    ));
    assert!(camera.contains("Math.max(scale(stage.clientWidth, height), CLEAR)"));
    assert!(camera.contains("camera.x = (W - Math.max(cw - fitRoom, W * k + 16) / k) / 2;"));
    assert!(camera.contains("Math.max(x, Math.min(camera.x + 8 / camera.k, end))"));
    assert!(read("js/level.js").contains(
        "'data-at': `${head.x} ${head.y} ${(frame ? frame.x + frame.width : places.width) - head.width}`"
    ));
    assert!(camera.contains("function revealBox(stage, box, camera, card) {"));
    let main = read("js/main.js");
    assert!(main.contains("revealBox(stage, box, camera, card);"));
    assert!(!main.contains("revealBox(stage, box, camera);"));
}
