//! The template view (23a, 23b; D391): its script and its style, which
//! only the local server sends, next to the page, at the paths below. No
//! delivery of the page holds them, so the limit of 180 000 bytes of each
//! delivery stays (D336); the two files together have their own limit of
//! 24 000 bytes, with no minification.

/// The path of the script on the local server.
pub const SCRIPT_PATH: &str = "/template.js";
/// The path of the style on the local server.
pub const STYLE_PATH: &str = "/template.css";
/// The most bytes of the script and the style together.
pub const LIMIT: usize = 24_000;

const SCRIPT: &str = include_str!("../files/template/template.js");
const STYLE: &str = include_str!("../files/template/template.css");

/// The script: `"use strict";` and one function that runs at once; it
/// registers the function of the view for the page.
#[must_use]
pub fn script(version: &str) -> String {
    format!(
        "\"use strict\";\n(function () {{\n{}}})();\n",
        super::named(SCRIPT, version)
    )
}

/// The style.
#[must_use]
pub fn style(version: &str) -> String {
    super::named(STYLE, version)
}

#[cfg(test)]
mod tests {
    use super::{LIMIT, script, style};
    use crate::{Mode, local_page, served_page, service};

    #[test]
    fn the_template_view_is_in_no_delivery_and_has_at_most_24_000_bytes() {
        let (script, style) = (script("0.1.0"), style("0.1.0"));
        let bytes = script.len() + style.len();
        println!("the template view: {bytes} bytes");
        assert!(bytes <= LIMIT, "the template view has {bytes} bytes");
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
            assert!(!text.contains("function makeTemplates"));
            assert!(!text.contains(".tpl-row"));
        }
        for mode in Mode::ALL {
            assert!(!crate::script("0.1.0", mode).contains("tplRule"));
        }
    }

    #[test]
    fn only_the_served_page_loads_the_template_view() {
        let (page, policy) = served_page(
            "0.1.0",
            "{}",
            "https://share.example",
            &"0".repeat(64),
            None,
        );
        assert!(page.contains("<link rel=\"stylesheet\" href=\"/template.css\">"));
        assert!(page.contains("<script src=\"/template.js\"></script>\n<script>"));
        assert!(policy.contains("script-src 'self' 'sha256-"));
        assert!(policy.contains("style-src 'self' 'sha256-"));
        assert!(policy.contains("connect-src 'self';"));
        assert!(policy.starts_with("default-src 'none'; img-src data:;"));
        assert!(page.contains("<link rel=\"icon\" href=\"data:,\">"));
        let local = local_page("0.1.0", "{}", Some("https://share.example"), None);
        assert!(!local.contains("/template.js") && !local.contains("'self'"));
    }
}
