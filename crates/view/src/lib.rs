//! The view: the HTML, the style and the script of the interactive page, without data.
//!
//! The files are in `files/` (16a, "The view"): `view.html` with one token
//! at each place where the local page and the view of the share service
//! differ, `ground.js`, and the style and the script in files of at most
//! 350 lines, joined here in one fixed order at build time. This crate
//! gives the local page of `open`: one file with everything inline (12a),
//! with a content policy that allows only its own inline blocks (12g),
//! and the four files of the view of the share service (`service`).

#![forbid(unsafe_code)]

use ikarita_model::NAME;

mod policy;
pub mod service;

pub use policy::policy;

/// The list of the files of a folder of `files/` in their order, and their
/// joined text.
macro_rules! joined {
    ($($path:literal),* $(,)?) => {
        (
            &[$($path),*],
            concat!($(include_str!(concat!("../files/", $path))),*),
        )
    };
}

/// The style files in their order, and the joined style.
const STYLE: (&[&str], &str) = joined!(
    "css/grounds.css",
    "css/base.css",
    "css/bar.css",
    "css/stage.css",
    "css/boxes.css",
    "css/marks.css",
    "css/legend.css",
    "css/tree.css",
    "css/card.css",
);

/// The script files in their order, and their joined text. The order
/// matters only for the code that runs at once: `main.js` is last.
const SCRIPT: (&[&str], &str) = joined!(
    "js/dom.js",
    "js/words.js",
    "js/marks.js",
    "js/data.js",
    "js/unlock.js",
    "js/shapes.js",
    "js/code.js",
    "js/position.js",
    "js/box.js",
    "js/folder.js",
    "js/level.js",
    "js/paint.js",
    "js/motion.js",
    "js/camera.js",
    "js/stage.js",
    "js/note.js",
    "js/legend.js",
    "js/views.js",
    "js/path.js",
    "js/treerows.js",
    "js/tree.js",
    "js/cardlists.js",
    "js/usedfor.js",
    "js/limits.js",
    "js/card.js",
    "js/copy.js",
    "js/shared.js",
    "js/sendshare.js",
    "js/main.js",
);

/// The HTML of the page, with its tokens.
const HTML: &str = include_str!("../files/view.html");

/// The script of the ground: one line (12g).
const GROUND: &str = include_str!("../files/ground.js");

/// The files of the style, in their order (16a).
#[must_use]
pub fn style_files() -> &'static [&'static str] {
    STYLE.0
}

/// The files of the script, in their order (16a).
#[must_use]
pub fn script_files() -> &'static [&'static str] {
    SCRIPT.0
}

/// The licence line of the page (12a, "The order of the file").
#[must_use]
pub fn licence_line(version: &str) -> String {
    format!(
        "<!-- {NAME} {version} (https://github.com/{NAME}-dev/{NAME}) wrote this page. Its script and its style have the licence MIT OR Apache-2.0. The map in it belongs to the owner of the repository. -->"
    )
}

/// A text of the view with `{{NAME}}` and `{{VERSION}}` replaced (16a).
#[must_use]
pub fn named(text: &str, version: &str) -> String {
    text.replace("{{NAME}}", NAME)
        .replace("{{VERSION}}", version)
}

/// The joined style.
#[must_use]
pub fn style(version: &str) -> String {
    named(STYLE.1, version)
}

/// The joined script: `"use strict";` and one function that runs at once,
/// with the files inside it in the order of the list (16a).
#[must_use]
pub fn script(version: &str) -> String {
    format!(
        "\"use strict\";\n(function () {{\n{}}})();\n",
        named(SCRIPT.1, version)
    )
}

/// The snapshot in the data block of a local page (12a): each `<` of the
/// JSON text as `<`, so that no text of the data can end the block.
#[must_use]
pub fn data_block(snapshot: &str) -> String {
    format!(
        "<script type=\"application/json\" id=\"{NAME}-data\">{}</script>",
        snapshot.trim_end_matches('\n').replace('<', "\\u003c")
    )
}

/// The local page (12a, 16a): one HTML file with the licence line, the
/// content policy, the script of the ground, the style, the data block and
/// the script inline. `snapshot` is the text of the snapshot (14a).
///
/// `service` is the share service of a page of the mode `local`, in the
/// normalised form of 14a (`<scheme>://<host>[:<port>]`, which holds no
/// character that HTML or a policy reads): the policy allows requests to
/// it, and a `<meta>` names it for the button `Share` (D192). It is never
/// in the snapshot (14a, rule 6). The page of `open --out` has none.
#[must_use]
pub fn local_page(version: &str, snapshot: &str, service: Option<&str>) -> String {
    debug_assert!(service.is_none_or(|text| {
        text.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".:/-[]".contains(&b))
    }));
    let ground = policy::inline_text(named(GROUND, version).trim_end());
    let style = policy::inline_text(&format!("\n{}", style(version)));
    let script = policy::inline_text(&format!("\n{}", script(version)));
    let mut head = policy::policy_meta(&[&ground, &script], &[&style], service);
    if let Some(service) = service {
        head.push_str(&format!(
            "\n<meta name=\"{NAME}-share-service\" content=\"{service}\">"
        ));
    }
    let view = named(HTML, version)
        .replace("{{LICENCE}}", &licence_line(version))
        .replace("{{POLICY}}", &head)
        .replace("{{GROUND}}", &format!("<script>{ground}</script>"))
        .replace("{{STYLE}}", &format!("<style>{style}</style>"))
        .replace("{{SCRIPT}}", &format!("<script>{script}</script>"));
    // The data goes in last, so that no text of the data is read as a
    // token. The data block is not a script that runs, so the policy
    // needs no hash for it.
    match view.split_once("{{DATA}}") {
        Some((before, after)) => format!("{before}{}{after}", data_block(snapshot)),
        None => view,
    }
}

#[cfg(test)]
mod page_tests;
#[cfg(test)]
mod policy_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod words_tests;
