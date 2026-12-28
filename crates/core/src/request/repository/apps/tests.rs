//! The rows of a program (33j): the number of its pages, for each way that a framework has to make one.

use ikarita_model::{EntryPoint, Interface, Page, Part, PartKind, Place, Role};

use super::Ways;
use crate::tests::kinds::map_part;

const FILE: PartKind = PartKind::new("js-file", Role::Inside, "TypeScript file");

fn file(path: &str) -> Part {
    map_part(
        &format!("js-file:{path}"),
        &FILE,
        path,
        None,
        Place::file(path),
    )
}

/// The rows of an App with these files (the path, the label of the page and
/// the rule that found it) and these routes.
fn rows(pages: &[(&str, &str, &str)], urls: &[&str]) -> Vec<String> {
    let mut parts: Vec<Part> = pages
        .iter()
        .map(|(path, label, pattern)| {
            let mut own = file(path);
            own.pages = vec![Page {
                label: (*label).to_owned(),
                pattern: (*pattern).to_owned(),
                place: Place::file(path),
            }];
            own
        })
        .collect();
    let mut routes = file("routes.ts");
    routes.entry_points = urls
        .iter()
        .map(|label| EntryPoint {
            interface: Interface::Rest,
            label: (*label).to_owned(),
            pattern: "route".to_owned(),
            place: Place::file("routes.ts"),
            page: None,
        })
        .collect();
    parts.push(routes);
    let mut ways = Ways::default();
    parts.iter().for_each(|part| ways.add(part));
    ways.rows(false)
}

const APP: &str = "next-app-page";

#[test]
fn an_app_with_several_pages_of_one_rule() {
    let pages = [
        ("app/page.tsx", "/", APP),
        ("app/login/page.tsx", "/login", APP),
        ("app/dashboard/page.tsx", "/dashboard", APP),
        (
            "app/dashboard/add-item/page.tsx",
            "/dashboard/add-item",
            APP,
        ),
    ];
    assert_eq!(rows(&pages, &[]), ["4 pages · /dashboard, /, /login"]);
    assert_eq!(rows(&pages[..1], &[]), ["1 page · /"]);
}

/// Two files can answer one URL (a slot of Next.js): it is one page.
#[test]
fn one_page_from_two_files() {
    let pages = [
        ("app/team/page.tsx", "/team", APP),
        ("app/@side/team/page.tsx", "/team", APP),
        ("app/page.tsx", "/", APP),
    ];
    assert_eq!(rows(&pages, &[]), ["2 pages · /, /team"]);
}

#[test]
fn pages_of_two_rules_are_all_there() {
    let pages = [
        ("app/page.tsx", "/", APP),
        ("app/login/page.tsx", "/login", APP),
        ("pages/help.tsx", "/help", "next-page"),
        ("pages/old/list.tsx", "/old/list", "next-page"),
    ];
    assert_eq!(rows(&pages, &[]), ["4 pages · /, /help, /login …"]);
}

/// A template has no URL of its own: the row of the URLs says them.
#[test]
fn templates_have_a_number_and_no_url() {
    let pages = [
        (
            "views/shop/list.blade.php",
            "shop/list.blade.php",
            "laravel-view",
        ),
        (
            "views/shop/show.blade.php",
            "shop/show.blade.php",
            "laravel-view",
        ),
        ("src/pages/Cart.vue", "Cart.vue", "inertia-page"),
    ];
    assert_eq!(
        rows(&pages, &["GET /shop", "GET /shop/{id}"]),
        ["2 URLs · /shop", "3 pages"]
    );
}

/// `index.html` is a page with no URL beside one that has it.
#[test]
fn a_page_with_no_url_beside_one_with_a_url() {
    let pages = [
        ("app/page.tsx", "/", APP),
        ("index.html", "index.html", "html-page"),
    ];
    assert_eq!(rows(&pages, &[]), ["2 pages · / …"]);
}
