//! The items of "Entry points and pages" on the page of a part and on the
//! page of the part above it: the same text, in the same order, with the
//! links of each page.

use crate::reach::Reach;
use ikarita_model::{EntryPoint, Interface, Map, Page, Place};

use crate::pages::{map_files, page_paths};
use crate::tests::maps::MapMaker;

fn point(interface: Interface, label: &str, place: Place) -> EntryPoint {
    EntryPoint {
        page: None,
        interface,
        label: label.to_owned(),
        pattern: "rails-route".to_owned(),
        place,
    }
}

fn page(label: &str, path: &str) -> Page {
    Page {
        label: label.to_owned(),
        pattern: "rails-view".to_owned(),
        place: Place::file(path),
    }
}

/// `crate:a` holds `a::x` and `a::y`; both have entry points with the
/// same label, and pages. The items of `a::y` are given out of order.
fn two_owners() -> Map {
    MapMaker::new()
        .tops(&["crate:a"])
        .inside("crate:a", &["module:a::x", "module:a::y"])
        .with("module:a::x", |part| {
            part.entry_points
                .push(point(Interface::Rest, "GET /b", Place::line("x.rb", 2)));
            part.entry_points
                .push(point(Interface::Rest, "GET /a", Place::line("x.rb", 1)));
            part.pages.push(page("show", "x/show.html.erb"));
        })
        .with("module:a::y", |part| {
            part.pages.push(page("index", "y/index.html.erb"));
            part.entry_points
                .push(point(Interface::Mcp, "tool `a`", Place::line("y.rb", 3)));
            part.entry_points
                .push(point(Interface::Rest, "GET /a", Place::line("y.rb", 1)));
        })
        .build()
}

/// The lines of the section "Entry points and pages" of a page.
fn section(page: &str) -> Vec<&str> {
    page.split("## Entry points and pages\n\n")
        .nth(1)
        .and_then(|rest| rest.split("\n\n").next())
        .expect("the section")
        .lines()
        .collect()
}

#[test]
fn the_page_above_lists_the_items_of_each_part_in_order_with_their_part() {
    let map = two_owners();
    let files = map_files(&map, &Reach::default(), "0.0.0");
    let paths = page_paths(&map);
    let path = |name: &str| {
        paths
            .iter()
            .find(|(part, _)| part.as_str() == name)
            .map(|(_, path)| path.clone())
            .expect("a page")
    };
    let text = |path: &str| {
        let file = files.iter().find(|file| file.path == path).expect("a file");
        String::from_utf8(file.bytes.clone()).expect("UTF-8")
    };
    let top = text(&path("crate:a"));
    let up = "../".repeat(path("crate:a").matches('/').count() + 2);
    let x = format!("[module `a::x`]({})", "a/x.md");
    let y = format!("[module `a::y`]({})", "a/y.md");
    assert_eq!(
        section(&top),
        [
            format!("- REST `GET /a` · {x} · [`x.rb:1`]({up}x.rb#L1)"),
            format!("- REST `GET /a` · {y} · [`y.rb:1`]({up}y.rb#L1)"),
            format!("- REST `GET /b` · {x} · [`x.rb:2`]({up}x.rb#L2)"),
            format!("- MCP `` tool `a` `` · {y} · [`y.rb:3`]({up}y.rb#L3)"),
            format!("- Page `index` · {y} · [`y/index.html.erb`]({up}y/index.html.erb)"),
            format!("- Page `show` · {x} · [`x/show.html.erb`]({up}x/show.html.erb)"),
        ]
    );
    let own = text(&path("module:a::y"));
    let up = "../".repeat(path("module:a::y").matches('/').count() + 2);
    assert_eq!(
        section(&own),
        [
            format!("- REST `GET /a` · [`y.rb:1`]({up}y.rb#L1)"),
            format!("- MCP `` tool `a` `` · [`y.rb:3`]({up}y.rb#L3)"),
            format!("- Page `index` · [`y/index.html.erb`]({up}y/index.html.erb)"),
        ]
    );
}
