//! The number of URLs in the picture is never larger or smaller than what the
//! map knows with no word about it (33c, D1071).

use ikarita_model::{NotFollowed, RouteGap};

use super::super::layout::{LINE, width};
use super::*;
use crate::request::text_width;

/// The flow of the shop, after a change of its facts.
fn flow(change: impl Fn(&mut Facts)) -> Flow {
    let core = core(&FOLDERS);
    let mut facts = facts();
    change(&mut facts);
    let all = [ReaderFacts {
        reader: ReaderId::Rust,
        facts,
    }];
    let mut made = flows(&core.map, &all, &core.tree);
    made.remove(0)
}

fn not_followed(app: &str, gaps: Vec<RouteGap>) -> NotFollowed {
    NotFollowed {
        app: name(app),
        ending: ".rs".to_owned(),
        text: "This list can miss an address.".to_owned(),
        gaps,
        unread: Vec::new(),
    }
}

#[test]
fn the_number_says_that_more_routes_are_not_read() {
    for gap in [
        RouteGap::Libraries(vec!["utoipa-axum".to_owned()]),
        RouteGap::Call,
    ] {
        let flow =
            flow(|facts| facts.not_followed = vec![not_followed("crate:shop", vec![gap.clone()])]);
        assert_eq!(
            own(&flow, "routes.rs").lines[0],
            "2 URLs · more are not read"
        );
        assert_eq!(
            flow.summary,
            "2 URLs in 1 file · more are not read · a request can reach 1 table · 1 page shown"
        );
        // The line is a button with a border and a sign: the box does not cut
        // it.
        let text = text_width("2 URLs · more are not read", LINE);
        assert!(width(&[own(&flow, "routes.rs")], 0) >= 22 + text + 25);
    }
}

#[test]
fn an_app_whose_routes_are_all_read_does_not_say_it() {
    let gap = || vec![RouteGap::Libraries(vec!["utoipa-axum".to_owned()])];
    for own_facts in [
        not_followed("crate:shop", Vec::new()),
        not_followed("crate:other", gap()),
    ] {
        let flow = flow(|facts| facts.not_followed = vec![own_facts.clone()]);
        assert_eq!(own(&flow, "routes.rs").lines[0], "2 URLs in 1 file");
        assert!(!flow.summary.contains("not read"), "{}", flow.summary);
    }
}

#[test]
fn an_app_with_tables_that_are_not_read_says_it_next_to_their_number() {
    let words = "the tables of SQLModel are not read yet";
    let mut own = not_followed("crate:shop", Vec::new());
    own.unread = vec![words.to_owned()];
    let some = flow(|facts| facts.not_followed = vec![own.clone()]);
    assert_eq!(
        some.summary,
        format!("2 URLs in 1 file · a request can reach 1 table · {words} · 1 page shown")
    );
    let none = flow(|facts| {
        facts.not_followed = vec![own.clone()];
        facts.tables.clear();
    });
    assert_eq!(
        none.summary,
        format!("2 URLs in 1 file · {words} · 1 page shown")
    );
}

/// Two servers in one App: the box of the first one has its own URLs, and the
/// line at the bottom has all.
#[test]
fn the_box_of_the_routes_counts_only_its_own_urls() {
    let flow = flow(|facts| {
        facts.starts.push(RouteStart {
            owner: name("module:shop::report"),
            label: "GET /metrics".to_owned(),
            place: Place::file("src/report.rs"),
            way_in: "src/report.rs".to_owned(),
            through: Vec::new(),
            to: Some(Stop::member("src/report.rs", "one")),
        });
    });
    assert_eq!(own(&flow, "routes.rs").lines[0], "2 URLs in 1 file");
    assert_eq!(own(&flow, "report.rs").kind, "1 URL");
    assert!(flow.summary.starts_with("3 URLs in 2 files · "));
}
