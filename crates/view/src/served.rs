//! The edit of a description (29c; D526): its script and its style, which
//! only the local server sends, next to the page. No delivery of the page
//! holds them, so the limit of 192 000 bytes of each delivery stays (D336);
//! the two files together have at most 24 000 bytes, with no minification.

/// The most bytes of the script and the style together.
pub const LIMIT: usize = 24_000;

const JS: &str = "text/javascript; charset=utf-8";
const CSS: &str = "text/css; charset=utf-8";

const FILES: [(&str, &str, &str); 2] = [
    ("/edit.css", CSS, include_str!("../files/served/edit.css")),
    ("/edit.js", JS, include_str!("../files/served/edit.js")),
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
/// function for the page.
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
    use super::{LIMIT, files};
    use crate::{Mode, local_page, served_page, service};

    #[test]
    fn the_edit_is_in_no_delivery_and_has_at_most_24_000_bytes() {
        let files = files("0.1.0");
        for pair in files.chunks(2) {
            let bytes: usize = pair.iter().map(|file| file.text.len()).sum();
            println!("{} and {}: {bytes} bytes", pair[0].path, pair[1].path);
            assert!(bytes <= LIMIT, "{} has {bytes} bytes", pair[1].path);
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
        assert!(page.contains("<link rel=\"stylesheet\" href=\"/edit.css\">"));
        assert!(page.contains("<script src=\"/edit.js\"></script>\n<script>"));
        assert!(policy.contains("script-src 'self' 'sha256-"));
        assert!(policy.contains("style-src 'self' 'sha256-"));
        assert!(policy.contains("connect-src 'self';"));
        assert!(policy.starts_with("default-src 'none'; img-src data:;"));
        assert!(page.contains("<link rel=\"icon\" href=\"data:,\">"));
        let local = local_page("0.1.0", "{}", Some("https://share.example"), None);
        assert!(!local.contains("/edit.js") && !local.contains("'self'"));
    }
}
