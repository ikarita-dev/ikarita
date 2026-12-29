//! The tests of the files of the site (D180): the parts, the tokens, the
//! guide, and the page of the live map.

use std::path::{Path, PathBuf};

use super::docs::{GROUPS, docs_address, names};
use super::projects::{PROJECTS_VERSION, PROJECTS_VIEW};
use super::{GUIDE, MOVED, site_files};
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

/// A page of a live map: it is a page of the view, not of the site.
fn is_map(path: &str) -> bool {
    path.starts_with("site/example") && path != "site/examples.html"
}

#[test]
fn each_page_has_its_title_its_description_and_the_preview_of_a_link() {
    for (path, page) in pages() {
        if is_map(&path) {
            continue;
        }
        for part in [
            "<title>",
            "<meta name=\"description\" content=\"",
            "<meta property=\"og:title\" content=\"",
            "<meta property=\"og:description\" content=\"",
            "<meta property=\"og:image\" content=\"https://",
            "<link rel=\"icon\"",
            // The page for agents that covers the page (D696).
            "<link rel=\"describedby\" type=\"text/plain\" href=\"/llms.txt\">",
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
        // Guide in the two forms of the bar, and the page in the two forms of
        // the menu.
        assert_eq!(page.matches(" aria-current=\"page\"").count(), 4, "{name}");
        let next = GUIDE
            .get(at + 1)
            .map(|(next, _)| format!("<a class=\"g-next\" href=\"/guide/{next}\">"));
        match next {
            Some(link) => assert!(page.contains(&link), "{name}"),
            None => assert!(!page.contains("g-next"), "{name}"),
        }
    }
}

/// Each page of the Docs is one time in the menu, on the first page and in
/// one group, and no file of the folder has no place in it (39a).
#[test]
fn each_page_of_the_docs_is_in_one_group_and_in_the_menu() {
    let pages = pages();
    let page = |name: &str| {
        let path = format!("site/docs/{name}.html");
        let found = pages.iter().find(|(own, _)| *own == path);
        &found.expect("a page of the Docs").1
    };
    let all = || GROUPS.iter().flat_map(|(_, pages)| pages.iter());
    for own in all() {
        let link = format!("<li><a href=\"{}\">{}</a>", own.address, own.title);
        // The two forms of the menu, and the list of the first page.
        let (text, _) = page("index").split_once("<footer").expect("the foot");
        assert_eq!(text.matches(&link).count(), 3, "{link}");
        assert!(!own.line.is_empty() && !own.line.ends_with('.'), "{link}");
        let Some(name) = own.address.strip_prefix("/docs/") else {
            continue;
        };
        let text = page(name);
        assert!(text.contains(&format!("<title>{}: ", own.title)), "{name}");
        // Docs in the bar, and the page in the two forms of the menu.
        assert_eq!(text.matches(" aria-current=\"page\"").count(), 4, "{name}");
    }
    let files = pages
        .iter()
        .filter(|(path, _)| path.starts_with("site/docs/"))
        .count();
    let sources = std::fs::read_dir(root().join("share-service/site/docs"));
    assert_eq!(sources.expect("the folder").count(), files);
}

/// The page Limits has each general limit of the map (D186), and the page
/// of the frameworks the number of services of the catalog, from the code.
#[test]
fn the_docs_have_the_limits_and_the_number_of_services_of_the_code() {
    let limits = text("docs/limits.html");
    let section = super::between(&limits, "id=\"not-there\"", "</section>").expect("the section");
    for text in ikarita_core::GENERAL_NOT_LOOKED_FOR {
        assert!(section.contains(&format!("<li>{text}</li>")), "{text}");
    }
    let count = ikarita_model::catalog().targets().len();
    let frameworks = text("docs/frameworks.html");
    assert!(frameworks.contains(&format!(
        "the catalog has {count} services and database engines"
    )));
    for (path, page) in pages() {
        assert!(
            !path.starts_with("site/docs/") || !page.contains("{{"),
            "{path}"
        );
    }
}

/// The README has no build step: this test keeps its table equal to the code.
#[test]
fn the_readme_has_the_table_of_the_frameworks_of_the_code() {
    let readme = std::fs::read_to_string(root().join("README.md")).expect("the README");
    let rows = super::frameworks::readme_rows();
    assert!(readme.contains(&rows), "README.md must have:\n{rows}");
}

/// A page of the Docs is short: one question, at most 900 words. The page
/// with the help of each command is the exception (39a).
#[test]
fn each_page_of_the_docs_has_at_most_900_words() {
    for (path, page) in pages() {
        if !path.starts_with("site/docs/") || path == "site/docs/commands.html" {
            continue;
        }
        let main = super::between(&page, "<main", "</main>").expect("its text");
        let words: usize = main
            .split('<')
            .filter_map(|part| part.split_once('>'))
            .map(|(_, text)| text.split_whitespace().count())
            .sum();
        assert!(words <= 900, "{path} has {words} words");
    }
}

/// An old address of the guide still answers, with a link for each of its
/// sections, and it is in no menu.
#[test]
fn a_moved_page_of_the_guide_links_to_the_new_place_of_each_section() {
    let pages = pages();
    for (name, title) in MOVED {
        let (_, page) = pages
            .iter()
            .find(|(path, _)| path == &format!("site/guide/{name}.html"))
            .expect("a moved page");
        assert!(page.contains(&format!("<h1>{title}</h1>")), "{name}");
        assert_eq!(page.matches(" aria-current=\"page\"").count(), 2, "{name}");
        let places: Vec<&str> = page
            .split("<li id=\"")
            .skip(1)
            .filter_map(|rest| rest.split_once('"').map(|(id, _)| id))
            .collect();
        assert!(places.len() >= 9, "{name}");
        for id in places {
            let link = format!("<li id=\"{id}\"><a href=\"/docs/");
            assert!(page.contains(&link), "{name}: {id}");
        }
    }
}

#[test]
fn the_live_map_is_the_view_of_this_version_with_its_data() {
    let pages = pages();
    for (name, part) in [
        ("example", "js-file:lib/payments.ts"),
        ("example-rails", "ruby-file:app/services/take_payment.rb"),
    ] {
        let (_, page) = pages
            .iter()
            .find(|(path, _)| path == &format!("site/{name}.html"))
            .expect("the live map");
        let data = page
            .find("<script type=\"application/json\" id=\"")
            .expect("the data block");
        let script = page
            .find(&format!("<script src=\"/v/{VERSION}/view.js\"></script>"))
            .expect("the script of the view");
        assert!(data < script);
        // The commit before has no payment, so that `What changed?` has it.
        assert!(page.contains(part), "{name}");
        assert!(!page.contains("{{NAME}}"), "{name}");
    }
}

#[test]
fn each_page_names_the_version_in_the_address_of_the_style_and_the_script() {
    // A new release has a new address, so no browser keeps the style or
    // the script of an older release for its hour of cache (D201).
    for (path, page) in pages() {
        if is_map(&path) {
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

/// The text of a file of the site.
fn text(name: &str) -> String {
    let files = site_files(&root(), VERSION).expect("the site");
    let (_, bytes) = files
        .iter()
        .find(|(path, _)| path == &format!("site/{name}"))
        .expect(name);
    String::from_utf8(bytes.clone()).expect("UTF-8")
}

/// The install script and the page for agents name the version of the
/// site and have no token left (30a, D531).
#[test]
fn the_install_script_and_llms_txt_name_the_version_of_the_site() {
    let script = text("install.sh");
    assert!(script.starts_with("#!/bin/sh\n"));
    assert!(script.contains(&format!("SITE_VERSION=\"{VERSION}\"\n")));
    let upper = ikarita_model::NAME.to_ascii_uppercase();
    assert!(script.contains(&format!("version=${{{upper}_VERSION:-$SITE_VERSION}}\n")));
    let llms = text("llms.txt");
    assert!(llms.contains("/install.sh | sh\n"));
    assert!(llms.contains(&format!("Version {VERSION},")));
    for (name, body) in [("install.sh", &script), ("llms.txt", &llms)] {
        assert!(!body.contains("{{"), "{name}");
    }
}

/// The runbook of the agent names the version, has no token left, and
/// stays short: an agent reads it in one time (30b, D690).
#[test]
fn setup_md_names_the_version_and_is_short() {
    let setup = text("setup.md");
    assert!(setup.starts_with("---\ntype: Runbook\n"));
    assert!(setup.contains(&format!("{} {VERSION}", ikarita_model::NAME)));
    assert!(!setup.contains("{{"));
    assert!(setup.lines().count() <= 120, "{}", setup.lines().count());
}

/// The sitemap has each page of the site for a reader, no page that
/// `robots.txt` disallows, and `robots.txt` names it (D696).
#[test]
fn the_sitemap_has_each_page_and_robots_txt_names_it() {
    let host = format!("https://{}.dev", ikarita_model::NAME);
    let sitemap = text("sitemap.xml");
    let found: Vec<&str> = sitemap
        .split("<loc>")
        .skip(1)
        .filter_map(|rest| rest.split_once("</loc>"))
        .map(|(address, _)| address.strip_prefix(&host).expect("the host"))
        .collect();
    let mut expected = ["/", "/examples", "/privacy", "/guide/"]
        .map(str::to_owned)
        .to_vec();
    expected.extend(GUIDE[1..].iter().map(|(name, _)| format!("/guide/{name}")));
    expected.extend(names().map(docs_address));
    assert_eq!(found, expected);
    assert_eq!(
        text("robots.txt"),
        format!(
            "User-agent: *\nDisallow: /s/\nDisallow: /api/\nDisallow: /example$\nDisallow: /example/\nDisallow: /examples/\n\nSitemap: {host}/sitemap.xml\n"
        )
    );
}

/// The page Examples and the maps of the projects say the same: each map
/// has its link and the link to its commit, and it uses the view of the
/// version that the page names, not the view of this version.
#[test]
fn the_page_examples_has_each_map_at_its_commit() {
    let list = text("examples.html");
    let maps: Vec<(String, String)> = pages()
        .into_iter()
        .filter(|(path, _)| path.starts_with("site/examples/"))
        .collect();
    assert_eq!(list.matches("<section class=\"ex\"").count(), maps.len());
    assert!(list.contains(&format!(" {PROJECTS_VERSION} made these maps on ")));
    for (path, page) in maps {
        let name = path
            .trim_start_matches("site/examples/")
            .trim_end_matches(".html");
        assert!(page.contains("<title>The map of "), "{name}");
        assert!(page.contains(&format!("<script src=\"/v/{PROJECTS_VIEW}/view.js\">")));
        let commit = super::between(&page, "\"commit\":{\"id\":\"", "\"").expect("the commit");
        let source =
            super::between(&page, "\"now\":\"https://github.com/", "/blob/").expect("the source");
        assert!(list.contains(&format!("href=\"/examples/{name}")), "{name}");
        let tree = format!(
            "https://github.com/{source}/tree/{commit}\">{source} at <code>{}</code>",
            &commit[..7]
        );
        assert!(list.contains(&tree), "{name}: {tree}");
        assert!(!page.contains("{{"), "{name}");
    }
}
