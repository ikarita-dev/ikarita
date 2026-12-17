//! The tests of the files of the site (D180): the parts, the tokens, the
//! guide, and the page of the live map.

use std::path::{Path, PathBuf};

use super::{GUIDE, site_files};
use crate::view::VERSION;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the root")
        .to_path_buf()
}

fn pages() -> Vec<(String, String)> {
    site_files(&root(), VERSION)
        .expect("the site")
        .into_iter()
        .filter(|(path, _)| path.ends_with(".html"))
        .map(|(path, bytes)| (path, String::from_utf8(bytes).expect("UTF-8")))
        .collect()
}

#[test]
fn each_page_has_its_title_its_description_and_the_preview_of_a_link() {
    for (path, page) in pages() {
        if path == "site/example.html" {
            continue;
        }
        for part in [
            "<title>",
            "<meta name=\"description\" content=\"",
            "<meta property=\"og:title\" content=\"",
            "<meta property=\"og:description\" content=\"",
            "<meta property=\"og:image\" content=\"https://",
            "<link rel=\"icon\"",
            "<header class=\"bar\">",
            "<main id=\"main\"",
            "<footer class=\"foot\">",
        ] {
            assert_eq!(page.matches(part).count(), 1, "{path}: {part}");
        }
    }
}

#[test]
fn the_menu_of_the_guide_marks_its_page_and_links_to_the_next() {
    let pages = pages();
    for (at, (name, title)) in GUIDE.iter().enumerate() {
        let (_, page) = pages
            .iter()
            .find(|(path, _)| path == &format!("site/guide/{name}.html"))
            .expect("a page of the guide");
        assert!(page.contains(&format!("<h1>{title}</h1>")), "{name}");
        // Guide in the bar, and the page in the two forms of the menu.
        assert_eq!(page.matches(" aria-current=\"page\"").count(), 3, "{name}");
        let next = GUIDE
            .get(at + 1)
            .map(|(next, _)| format!("<a class=\"g-next\" href=\"/guide/{next}\">"));
        match next {
            Some(link) => assert!(page.contains(&link), "{name}"),
            None => assert!(!page.contains("g-next"), "{name}"),
        }
    }
}

#[test]
fn the_live_map_is_the_view_of_this_version_with_its_data() {
    let pages = pages();
    let (_, page) = pages
        .iter()
        .find(|(path, _)| path == "site/example.html")
        .expect("the live map");
    let data = page
        .find("<script type=\"application/json\" id=\"")
        .expect("the data block");
    let script = page
        .find(&format!("<script src=\"/v/{VERSION}/view.js\"></script>"))
        .expect("the script of the view");
    assert!(data < script);
    assert!(page.contains("crate:shop-store"));
}

#[test]
fn each_page_names_the_version_in_the_address_of_the_style_and_the_script() {
    // A new release has a new address, so no browser keeps the style or
    // the script of an older release for its hour of cache (D201).
    for (path, page) in pages() {
        if path == "site/example.html" {
            continue;
        }
        for file in ["site.css", "site.js"] {
            let address = format!("/site/{file}?v={VERSION}\"");
            assert_eq!(page.matches(&address).count(), 1, "{path}: {file}");
            assert_eq!(
                page.matches(&format!("/site/{file}\"")).count(),
                0,
                "{path}: {file}"
            );
        }
    }
}

#[test]
fn the_home_page_and_the_page_start_show_the_same_platforms() {
    let part = std::fs::read_to_string(root().join(super::SITE).join("parts/platforms.html"))
        .expect("the part");
    for (path, page) in pages() {
        let expected = usize::from(["site/home.html", "site/guide/start.html"].contains(&&*path));
        assert_eq!(page.matches(part.trim_end()).count(), expected, "{path}");
        assert!(!page.contains("{{PLATFORMS}}"), "{path}");
    }
}
