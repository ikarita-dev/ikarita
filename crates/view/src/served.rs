//! The parts of the page that need the local server: the edit of a
//! description (29c; D526) and the text of a file (34a). Only the server
//! sends their scripts and styles, next to the page. No delivery of the page
//! holds them, so the limit of 224 000 bytes of each delivery stays (D336);
//! each part has its own limit, with no minification.

/// The script files that the local server sends next to its page, in
/// `/share.js`: the button `Share`.
pub(crate) const NEXT_TO_PAGE: &[&str] = &["js/lock.js", "js/sendshare.js"];

/// The script file that only the page of the local server holds.
pub(crate) const ONLY_SERVED: &str = "js/server.js";

/// The most bytes of the style and the script of each part, in the order of
/// `FILES`: the edit, the text of a file, what is different for an address,
/// the reasons of the changes, the ages of the descriptions,
/// the button `Share`, the questions of the page.
pub const LIMITS: [usize; 7] = [24_000, 16_000, 21_500, 21_500, 3_000, 16_000, 2_000];

use crate::phone;

const JS: &str = "text/javascript; charset=utf-8";
const CSS: &str = "text/css; charset=utf-8";

const FILES: [(&str, &str, &str); 12] = [
    ("/edit.css", CSS, include_str!("../files/served/edit.css")),
    ("/edit.js", JS, include_str!("../files/served/edit.js")),
    ("/read.css", CSS, include_str!("../files/served/read.css")),
    ("/read.js", JS, include_str!("../files/served/read.js")),
    (
        "/differs.css",
        CSS,
        include_str!("../files/served/differs.css"),
    ),
    (
        "/differs.js",
        JS,
        include_str!("../files/served/differs.js"),
    ),
    ("/why.css", CSS, include_str!("../files/served/why.css")),
    (
        "/why.js",
        JS,
        concat!(
            include_str!("../files/served/why-lines.js"),
            include_str!("../files/served/why.js")
        ),
    ),
    ("/age.css", CSS, include_str!("../files/served/age.css")),
    ("/age.js", JS, include_str!("../files/served/age.js")),
    (
        "/share.js",
        JS,
        concat!(
            include_str!("../files/served/share.js"),
            include_str!("../files/js/lock.js"),
            include_str!("../files/js/sendshare.js")
        ),
    ),
    ("/here.js", JS, include_str!("../files/served/here.js")),
];

/// One file that only the local server sends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServedFile {
    pub path: &'static str,
    /// The value of `Content-Type`.
    pub kind: &'static str,
    pub text: String,
}

/// The files that the local server sends next to its page. A script is
/// `"use strict";` and one function that runs at once; it registers its
/// function for the page. The last two are for a narrow screen, and the page
/// asks for them itself (12h).
#[must_use]
pub fn files(version: &str) -> Vec<ServedFile> {
    FILES
        .iter()
        .map(|(path, kind, text)| {
            let text = if *kind == JS {
                super::comments::script(text)
            } else {
                super::comments::style(text)
            };
            let text = super::named(&text, version);
            ServedFile {
                path,
                kind,
                text: if *kind == JS {
                    format!("\"use strict\";\n(function () {{\n{text}}})();\n")
                } else {
                    text
                },
            }
        })
        .chain([
            ServedFile {
                path: "/phone.css",
                kind: CSS,
                text: phone::style(version),
            },
            ServedFile {
                path: "/phone.js",
                kind: JS,
                text: phone::script(version),
            },
        ])
        .collect()
}

/// The tags of the served page that load the files: the styles for its
/// head, the scripts for the place before its own script.
#[must_use]
pub(crate) fn tags() -> (String, String) {
    let (mut styles, mut scripts) = (String::new(), String::new());
    for (path, kind, _) in FILES {
        if kind == JS {
            scripts.push_str(&format!("<script src=\"{path}\"></script>\n"));
        } else {
            styles.push_str(&format!("<link rel=\"stylesheet\" href=\"{path}\">"));
        }
    }
    (styles, scripts)
}

#[cfg(test)]
mod tests {
    use super::{LIMITS, files};
    use crate::{Mode, local_page, served_page, service};

    #[test]
    fn the_served_parts_are_in_no_delivery_and_have_their_limits() {
        let mut files = files("0.1.0");
        // The two files of a narrow screen have their own limit (`phone.rs`).
        files.truncate(super::FILES.len());
        // The last two parts have no style.
        let (pairs, alone) = files.split_at(2 * (LIMITS.len() - 2));
        assert_eq!(alone.len(), 2);
        for (pair, limit) in pairs.chunks(2).chain(alone.chunks(1)).zip(LIMITS) {
            let bytes: usize = pair.iter().map(|file| file.text.len()).sum();
            let names: Vec<&str> = pair.iter().map(|file| file.path).collect();
            println!("{names:?}: {bytes} bytes");
            assert!(bytes <= limit, "{names:?} has {bytes} bytes");
        }
        let pages = [
            local_page("0.1.0", "{}", Some("https://share.example"), None),
            local_page("0.1.0", "{}", None, None),
            served_page(
                "0.1.0",
                "{}",
                "https://share.example",
                &"0".repeat(64),
                None,
            )
            .0,
        ];
        let shared: String = service::files("0.1.0").map(|(_, text)| text).concat();
        for text in pages.iter().chain([&shared]) {
            assert!(!text.contains("function makeEditor"));
            assert!(!text.contains(".edit-field"));
            assert!(!text.contains("function makeReader"));
            assert!(!text.contains(".read-body"));
            assert!(!text.contains("function makeDiffers"));
            assert!(!text.contains(".table-card"));
        }
        for mode in Mode::ALL {
            assert!(!crate::script("0.1.0", mode).contains("editRule"));
        }
    }

    #[test]
    fn only_the_served_page_loads_the_edit() {
        let (page, policy) = served_page(
            "0.1.0",
            "{}",
            "https://share.example",
            &"0".repeat(64),
            None,
        );
        assert!(page.contains("<link rel=\"stylesheet\" href=\"/edit.css\"><link rel=\"stylesheet\" href=\"/read.css\"><link rel=\"stylesheet\" href=\"/differs.css\"><link rel=\"stylesheet\" href=\"/why.css\"><link rel=\"stylesheet\" href=\"/age.css\">"));
        assert!(page.contains(
            "<script src=\"/edit.js\"></script>\n<script src=\"/read.js\"></script>\n<script src=\"/differs.js\"></script>\n<script src=\"/why.js\"></script>\n<script src=\"/age.js\"></script>\n<script src=\"/share.js\"></script>\n<script src=\"/here.js\"></script>\n<script>"
        ));
        assert!(policy.contains("script-src 'self' 'sha256-"));
        assert!(policy.contains("style-src 'self' 'sha256-"));
        assert!(policy.contains("connect-src 'self';"));
        assert!(policy.starts_with("default-src 'none'; img-src data:;"));
        assert!(page.contains("<link rel=\"icon\" href=\"data:,\">"));
        // The button `Share` comes from the server; a page in a file has it.
        let local = local_page("0.1.0", "{}", Some("https://share.example"), None);
        assert!(!page.contains("function startShare(") && local.contains("function startShare("));
        assert!(
            !local.contains("/edit.js") && !local.contains("/read.js") && !local.contains("'self'")
        );
    }
}
