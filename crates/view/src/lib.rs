//! The view: the HTML, the style and the script of the interactive page, without data.
//!
//! The files are in `files/` (16a, "The view"): `view.html` with one token
//! at each place where the local page and the view of the share service
//! differ, `ground.js`, and the style and the script in files of at most
//! 350 lines, joined here in one fixed order at build time. This crate
//! gives the local page of `open`: one file with everything inline (12a),
//! with a content policy that allows only its own inline blocks (12g),
//! and the four files of the view of the share service (`service`). Each
//! of the three deliveries (`Mode`) holds the same source files, without
//! the script files that it can never run (D335).

#![forbid(unsafe_code)]

use ikarita_model::NAME;

mod comments;
mod policy;
pub mod served;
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
    "css/request.css",
    "css/way.css",
    "css/marks.css",
    "css/legend.css",
    "css/tree.css",
    "css/card.css",
);

/// The list of the files of a folder of `files/` in their order, each
/// with its text.
macro_rules! listed {
    ($($path:literal),* $(,)?) => {
        &[$(($path, include_str!(concat!("../files/", $path)))),*]
    };
}

/// The script files in their order, each with its text. The order matters
/// only for the code that runs at once: `main.js` is last.
const SCRIPT: &[(&str, &str)] = listed!(
    "js/dom.js",
    "js/words.js",
    "js/marks.js",
    "js/data.js",
    "js/lock.js",
    "js/unlock.js",
    "js/shapes.js",
    "js/code.js",
    "js/position.js",
    "js/packages.js",
    "js/box.js",
    "js/folder.js",
    "js/request.js",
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
    "js/routes.js",
    "js/reach.js",
    "js/follow.js",
    "js/way.js",
    "js/usedfor.js",
    "js/limits.js",
    "js/card.js",
    "js/copy.js",
    "js/shared.js",
    "js/sendshare.js",
    "js/server.js",
    "js/start.js",
    "js/main.js",
);

/// The three deliveries of the view (12a, 16a). Each holds the same source
/// files, without the script files that it can never run (D335).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The local page of `open`: its button `Share` sends to its share
    /// service (D192).
    Local,
    /// The page of `open --out`: its button `Share position` copies the
    /// link (D168). It has no share service.
    File,
    /// The view of the share service: a shared page, with no data block
    /// (14e), and the live map of the site, with a data block (16a).
    Shared,
}

impl Mode {
    /// The three modes.
    pub const ALL: [Self; 3] = [Self::Local, Self::File, Self::Shared];

    /// The script files that a page of this mode can never run (D335).
    #[must_use]
    pub fn left_out(self) -> &'static [&'static str] {
        match self {
            // No shared page, and `Share` in place of the copy.
            Self::Local => &[
                "js/unlock.js",
                "js/shared.js",
                "js/copy.js",
                served::ONLY_SERVED,
            ],
            // No share service and no shared page: no lock and no unlock.
            Self::File => &[
                "js/lock.js",
                "js/unlock.js",
                "js/shared.js",
                "js/sendshare.js",
                served::ONLY_SERVED,
            ],
            // Its own start, and the button `Share` is not active (D195).
            Self::Shared => &["js/start.js", "js/sendshare.js", served::ONLY_SERVED],
        }
    }
}

/// The HTML of the page, with its tokens.
const HTML: &str = include_str!("../files/view.html");

/// The script of the ground: one line (12g).
const GROUND: &str = include_str!("../files/ground.js");

/// The files of the style, in their order (16a).
#[must_use]
pub fn style_files() -> &'static [&'static str] {
    STYLE.0
}

/// The files of the script, in their order (16a): each file of all modes.
#[must_use]
pub fn script_files() -> Vec<&'static str> {
    SCRIPT.iter().map(|(path, _)| *path).collect()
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

/// The joined style, with no comment (D785).
#[must_use]
pub fn style(version: &str) -> String {
    named(&comments::style(STYLE.1), version)
}

/// The joined script of a mode: `"use strict";` and one function that
/// runs at once, with the files of the mode inside it in the order of the
/// list (16a, D335), with no comment line (D785).
#[must_use]
pub fn script(version: &str, mode: Mode) -> String {
    script_without(version, |path| mode.left_out().contains(&path))
}

/// The joined script without the files that `is_left_out` names.
fn script_without(version: &str, is_left_out: impl Fn(&str) -> bool) -> String {
    let joined: String = SCRIPT
        .iter()
        .filter(|(path, _)| !is_left_out(path))
        .map(|(_, text)| *text)
        .collect();
    format!(
        "\"use strict\";\n(function () {{\n{}}})();\n",
        named(&comments::script(&joined), version)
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
/// in the snapshot (14a, rule 6). The page of `open --out` has none. So a
/// page with a service has the script of the mode `local`, and a page
/// without one the script of the mode `file` (D335).
///
/// `older` is the version of the committed map when it is older than the
/// tool: a `<meta>` names it for the last line of the legend (D497). It is
/// never in the snapshot, so a share never shows it.
#[must_use]
pub fn local_page(
    version: &str,
    snapshot: &str,
    service: Option<&str>,
    older: Option<&str>,
) -> String {
    page(version, snapshot, service, None, older).0
}

/// The page that the local server sends (23b, D347): the page of the mode
/// `local`, which may send requests only to its own server
/// (`connect-src 'self'`), with the key of the server in a `<meta>` (D348).
/// Gives the page and its content policy, which the server also sends as
/// a header. `key` is hexadecimal.
/// `older` is as for `local_page`.
#[must_use]
pub fn served_page(
    version: &str,
    snapshot: &str,
    service: &str,
    key: &str,
    older: Option<&str>,
) -> (String, String) {
    debug_assert!(key.bytes().all(|b| b.is_ascii_hexdigit()));
    page(version, snapshot, Some(service), Some(key), older)
}

/// The page and its policy: with a service, the mode `local`; with a key,
/// the page of the local server; with `older`, the `<meta>` of an older
/// committed map.
fn page(
    version: &str,
    snapshot: &str,
    service: Option<&str>,
    key: Option<&str>,
    older: Option<&str>,
) -> (String, String) {
    debug_assert!(service.is_none_or(|text| {
        text.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".:/-[]".contains(&b))
    }));
    let ground = policy::inline_text(named(GROUND, version).trim_end());
    let style = policy::inline_text(&format!("\n{}", style(version)));
    let mode = if service.is_some() {
        Mode::Local
    } else {
        Mode::File
    };
    let script = script_without(version, |path| {
        if key.is_some() && path == served::ONLY_SERVED {
            return false;
        }
        mode.left_out().contains(&path) || (key.is_some() && served::NEXT_TO_PAGE.contains(&path))
    });
    let script = policy::inline_text(&format!("\n{script}"));
    let connect = if key.is_some() {
        Some("'self'")
    } else {
        service
    };
    let mut content = policy::policy(&[&ground, &script], &[&style], connect);
    if key.is_some() {
        // The edit of a description comes from the server itself (D526).
        // An empty icon: a browser asks no icon of the server (Firefox
        // asks one of each page that a server sends).
        content = content
            .replace("default-src 'none';", "default-src 'none'; img-src data:;")
            .replace("script-src ", "script-src 'self' ")
            .replace("style-src ", "style-src 'self' ");
    }
    let mut head = format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{content}\">");
    if let Some(service) = service {
        head.push_str(&format!(
            "\n<meta name=\"{NAME}-share-service\" content=\"{service}\">"
        ));
    }
    // A version of SemVer 2.0 holds no character that HTML reads (11c).
    if let Some(older) = older.filter(|text| {
        text.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".+-".contains(&b))
    }) {
        head.push_str(&format!(
            "\n<meta name=\"{NAME}-map-older\" content=\"{older}\">"
        ));
    }
    if let Some(key) = key {
        head.push_str(&format!("\n<meta name=\"{NAME}-key\" content=\"{key}\">"));
        head.push_str("\n<link rel=\"icon\" href=\"data:,\">");
    }
    // The served page loads the files of the server next to it, before its own
    // script, which calls it (D391, D526).
    let (link, tag) = if key.is_some() {
        let (styles, scripts) = served::tags();
        (format!("\n{styles}"), scripts)
    } else {
        (String::new(), String::new())
    };
    let view = named(HTML, version)
        .replace("{{LICENCE}}", &licence_line(version))
        .replace("{{POLICY}}", &head)
        .replace("{{GROUND}}", &format!("<script>{ground}</script>"))
        .replace("{{STYLE}}", &format!("<style>{style}</style>{link}"))
        .replace("{{SCRIPT}}", &format!("{tag}<script>{script}</script>"));
    // The data goes in last, so that no text of the data is read as a
    // token. The data block is not a script that runs, so the policy
    // needs no hash for it.
    let page = match view.split_once("{{DATA}}") {
        Some((before, after)) => format!("{before}{}{after}", data_block(snapshot)),
        None => view,
    };
    (page, content)
}

/// The scripts of the three modes, one after the other: for the tests of
/// text that each mode has, or that no mode has.
#[cfg(test)]
fn all_scripts(version: &str) -> String {
    Mode::ALL.map(|mode| script(version, mode)).concat()
}

#[cfg(test)]
mod modes_tests;
#[cfg(test)]
mod page_tests;
#[cfg(test)]
mod policy_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod words_tests;
