//! The tree, the path, the card, the position and the keys of the page
//! (12d, 12e, 12f) as text: the controls of the bar and their order, the
//! words of the script, the start position (audit of M3, finding 4), the
//! check of the links to the code, and the size of the view (12g).

use std::fs;
use std::path::Path;

use ikarita_model::NAME;

use super::{script, style};

fn read(path: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("files")
            .join(path),
    )
    .expect("a view file")
}

#[test]
fn the_bar_has_its_controls_in_the_order_of_12a() {
    let html = read("view.html");
    let at = |text: &str| {
        html.find(text)
            .unwrap_or_else(|| panic!("view.html has no {text}"))
    };
    let order = [
        "id=\"home\"",
        "id=\"parts\" type=\"button\" aria-controls=\"aside\" aria-pressed=\"true\" title=\"Show or hide the tree of parts\"",
        "<nav class=\"path\" id=\"path\" aria-label=\"Path\">",
        "role=\"tablist\" aria-label=\"View\"",
        "id=\"share\" type=\"button\" title=\"Share this position: the view, the open part and the selected part\"><svg class=\"share-icon\"",
        "</svg>Share position</button>",
        "id=\"ground\"",
        "</header>",
    ];
    for pair in order.windows(2) {
        assert!(at(pair[0]) < at(pair[1]), "{} before {}", pair[0], pair[1]);
    }
    assert!(html.contains("<div class=\"live\" id=\"live\" aria-live=\"polite\"></div>"));
    assert!(html.contains("<aside class=\"aside\" id=\"aside\" aria-label=\"Parts\"></aside>"));
    assert!(html.find("id=\"legend\"") < html.find("</main>"));
}

#[test]
fn the_script_has_the_words_of_the_tree_the_path_the_card_and_the_position() {
    let code = script("0.1.0");
    for words in [
        // 12d.
        "'Parts of the repository'",
        "`folder ${pathText}/`",
        ": its code is in ",
        " · inside this folder`",
        "`${CHANGED_INSIDE} this folder`",
        "'The top of the repository'",
        "'Go to the top of the repository'",
        "`Go to ${part.label}`",
        &format!("'{NAME}.tree'"),
        // 12e.
        "'No description in the code. The description of a part is its doc comment.'",
        "`From ${manifest.file}`",
        "Not on the map: ",
        "not read: ",
        "'From the doc comment'",
        "'Go to this part'",
        "'Close'",
        "`Open · ${plural(inside, 'part', 'parts')} inside`",
        "'Make the card larger'",
        "'Make the card smaller'",
        "'None in this picture.'",
        "`Indirect: ${plural(indirect, 'more part', 'more parts')}, through the parts above.`",
        "'Stable name: '",
        "`Removed since ",
        "'Entry points and pages'",
        "'Used by'",
        "rel: 'noopener noreferrer'",
        // 13b.
        "'Description changed, not committed.'",
        "'The age of the description is not known.'",
        "the oldest commit in this clone)",
        " this part after that.`",
        // 12f.
        "The position names a view that does not exist: ",
        "The position names a part that is not on this map: ",
        " The page shows home.",
        "The position names a part that was removed: ",
        " The page shows the place that contained it.",
        "The position names a part that is not in this picture: ",
        // The button Share of a local page (D192 to D195).
        "'Link copied.'",
        "' Each person who has this link can open the map.'",
        "`The link stops on ${shared.expires.slice(0, 10)} ${shared.expires.slice(11, 16)} UTC.`",
        "'This browser did not keep the delete key: only this message can delete the link.'",
        "'Link deleted.'",
        "' Nobody can open the map with it now.'",
        "'The link was not deleted.'",
        "'The map was not shared.'",
        "'To share it, run:'",
        "`The page could not reach the share service at ${service}.`",
        &format!(
            "`{NAME} share${{where}}${{service === 'https://{NAME}.dev' ? '' : ` --service ${{service}}`}}`"
        ),
        "'Delete link'",
        "' Each person who can open this page opens it at this position.'",
        "'The browser did not copy the link. Copy it from here.'",
        "`${data.repository}, ${count}`",
    ] {
        assert!(code.contains(words), "the script has no {words}");
    }
}

/// Audit of M3, finding 4: with no `#` in the address, the page starts at
/// `start` of the snapshot; it tests `#` in `location.href` (12f).
#[test]
fn the_page_starts_at_the_position_of_the_address_else_at_start() {
    let code = script("0.1.0");
    assert!(code.contains("readText(text === null ? start : text)"));
    // A shared page starts at the position of the address only (12f).
    assert!(code.contains("const start = data.mode === 'shared' ? '' : data.start;"));
    assert!(code.contains("const href = window.location.href;"));
    assert!(code.contains("href.includes('#')"));
    assert!(!code.contains("view: 'structure', open: data.homeOpen, sel: null };\n  draw"));
    // The history: pushState for a new view or level, replaceState else.
    assert!(code.contains("window.history[push ? 'pushState' : 'replaceState']"));
    assert!(code.contains("!how.replace && (level || view)"));
    assert!(code.contains("window.addEventListener('popstate',"));
    assert!(code.contains("window.addEventListener('hashchange',"));
}

/// 12e: the page accepts a base address only of the one form, so a false
/// snapshot cannot make a link to another site; each name of a path is
/// percent-encoded.
#[test]
fn a_link_to_the_code_has_the_one_form_of_12e() {
    let code = script("0.1.0");
    assert!(code.contains(
        r"const CODE_BASE = /^https:\/\/github\.com\/[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+\/blob\/[0-9a-f]{40}\/$/;"
    ));
    assert!(code.contains(r"percent(name, /[A-Za-z0-9\-._~]/)"));
    assert!(code.contains(r"percent(name, /[A-Za-z0-9\-._~:/@]/)"));
    assert!(code.contains("links.notCommitted.has(place.path)"));
}

/// 12g, "The size and the speed": the style and the script together, with
/// no minification, are at most 180 KB (D162, D195, D262, D286).
#[test]
fn the_style_and_the_script_are_at_most_180_kb() {
    let size = style("0.1.0").len() + script("0.1.0").len();
    assert!(
        size <= 180_000,
        "the style and the script have {size} bytes"
    );
}

/// 12f, "The keys": the page never takes a key with Ctrl, Cmd or Alt, and
/// Escape does nothing when an element already handled it.
#[test]
fn the_keys_leave_the_keys_of_the_browser() {
    let tree = read("js/tree.js");
    assert!(tree.contains("if (!item || event.ctrlKey || event.metaKey || event.altKey) return;"));
    let main = read("js/main.js");
    assert!(main.contains("if (event.key === 'Escape' && !event.defaultPrevented) escape();"));
}
