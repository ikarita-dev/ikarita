//! The two scripts of a page of the tool: the code of the first picture, and
//! the code that can wait until after it (12g, D1142). The view of the share
//! service has one script with all of it.

use super::joined_script;

/// The script files with the code that no first picture needs (12g): the
/// cards, the ways, the marks and the legend. A page of the tool has them in
/// a second block, which starts after the first picture or at the first
/// action (`finish` in `dom.js`). Each other file never names them at the
/// start.
pub(crate) const FILES: &[&str] = &[
    "js/marks.js",
    "js/code.js",
    "js/paint.js",
    "js/motion.js",
    "js/legend.js",
    "js/cardlists.js",
    "js/routes.js",
    "js/reach.js",
    "js/follow.js",
    "js/way.js",
    "js/usedfor.js",
    "js/limits.js",
    "js/card.js",
];

/// The start of the block of the later code: its type is no script.
pub(crate) const BLOCK: &str = "<script type=\"text/plain\" id=\"later\">";

/// Tells Chromium that all the code of a script runs at the start: it then
/// reads each function one time and not two times (12g). For another browser
/// it is a comment.
pub(crate) const ALL_AT_START: &str = "//# allFunctionsCalledOnLoad";

/// The text of the script of the first picture, and of the block of the
/// later code, with the files that `is_held` names. The two have one scope,
/// so no function is around them. The last line of the later code says that all
/// of it ran (`finish` in `dom.js`).
pub(crate) fn scripts(version: &str, is_held: impl Fn(&str) -> bool) -> (String, String) {
    let first = joined_script(version, |path| is_held(path) && !FILES.contains(&path));
    let later = joined_script(version, |path| is_held(path) && FILES.contains(&path));
    (
        format!("\n{ALL_AT_START}\n\"use strict\";\n{first}"),
        format!("\n\"use strict\";\n{later}isWhole = true;\n"),
    )
}
