use std::collections::BTreeSet;

use ikarita_model::{Page, Place, RouteGap};

use super::{Known, PartState, Points, Touched, touched};
use crate::build::CoreMap;
use crate::differs::tests::{CODE, made, ways};

const IN: &[&str] = &["POST /in"];

/// The change of these files between two codes of one app.
fn between(before: (&CoreMap, &str), now: (&CoreMap, &str), files: &[(char, &str)]) -> Touched {
    let paths: Vec<&str> = files.iter().map(|(_, path)| *path).collect();
    let files: Vec<(char, String)> = files
        .iter()
        .map(|(letter, path)| (*letter, (*path).to_owned()))
        .collect();
    touched(&Points {
        now: now.0,
        before: before.0,
        files: &files,
        ways_now: &ways(now.0, now.1, &paths),
        ways_before: &ways(before.0, before.1, &paths),
    })
}

fn paths(all: &[super::Url]) -> Vec<&str> {
    all.iter().map(|url| url.path.as_str()).collect()
}

/// `limit` uses no table and no service: the way of the address does not name
/// it, but the URL runs it.
#[test]
fn a_changed_function_that_uses_nothing_is_run_by_its_url() {
    let map = made(CODE, IN, &[], false);
    let code = CODE.replace("write(1)", "write(2)");
    let found = between((&map, CODE), (&map, &code), &[('M', "a.rs")]);
    assert!(found.runs);
    assert_eq!((paths(&found.urls), found.first), (vec!["/in"], 1));
    assert_eq!((found.total, found.known), (1, Known::Follows));
    let [part] = &found.parts[..] else {
        panic!("{:?}", found.parts)
    };
    assert_eq!((&*part.path, part.state), ("a.rs", PartState::Changed));
    assert_eq!(part.urls.len(), 1);
}

#[test]
fn a_change_outside_each_function_says_only_that_the_url_uses_the_file() {
    let map = made(CODE, IN, &["users"], false);
    let code = format!("{CODE}\nstruct Limit;\n");
    let found = between((&map, CODE), (&map, &code), &[('M', "a.rs")]);
    assert!(!found.runs && found.first == 0);
    assert_eq!(paths(&found.urls), ["/in"]);
    assert!(found.others.is_empty());
}

#[test]
fn a_file_that_only_lists_urls_changes_none_of_them() {
    let before = made(CODE, IN, &[], false);
    let now = made(CODE, &["POST /in", "GET /in", "GET /b/{id}"], &[], false);
    let found = between((&before, CODE), (&now, CODE), &[('M', "routes.rs")]);
    assert!(found.urls.is_empty() && found.parts[0].lists);
    let new: Vec<_> = found
        .new
        .iter()
        .map(|(url, methods)| (url.path.as_str(), methods.join(" ")))
        .collect();
    assert_eq!(
        new,
        [("/b/{id}", "GET".to_owned()), ("/in", "GET".to_owned())]
    );
    let back = between((&now, CODE), (&before, CODE), &[('M', "routes.rs")]);
    assert_eq!((back.new.len(), back.lost.len()), (0, 2));
}

#[test]
fn another_name_of_a_parameter_is_no_new_url() {
    let before = made(CODE, &["GET /b/:id"], &[], false);
    let now = made(CODE, &["GET /b/{book}"], &[], false);
    let found = between((&before, CODE), (&now, CODE), &[('M', "routes.rs")]);
    assert!(found.new.is_empty() && found.lost.is_empty());
}

#[test]
fn tests_documents_manifests_and_the_map_itself_are_no_change_of_the_app() {
    let map = made(CODE, IN, &[], false);
    let page = format!("{}/README.md", crate::pages::map_folder());
    let files = [
        ('M', "tests/a.rs"),
        ('A', "README.md"),
        ('M', "Cargo.toml"),
        ('M', &*page),
        ('M', "Cargo.lock"),
    ];
    let found = between((&map, CODE), (&map, CODE), &files);
    assert!(found.parts.is_empty() && found.urls.is_empty());
}

#[test]
fn an_app_with_routes_that_are_not_read_is_not_known() {
    let mut map = made(CODE, IN, &[], false);
    let app = map.map.parts[0].name.clone();
    let gaps = BTreeSet::from([RouteGap::Call]);
    map.reach.route_gaps.insert(app, gaps.clone());
    let found = between((&map, CODE), (&map, CODE), &[('M', "a.rs")]);
    assert_eq!(found.known, Known::No(gaps.clone()));
    // The URLs that it found stay.
    assert_eq!((found.urls.len(), found.gaps), (1, gaps));
}

#[test]
fn a_removed_file_has_the_urls_that_still_exist() {
    let before = made(CODE, &["POST /in", "GET /old"], &[], false);
    let mut now = made(CODE, IN, &[], false);
    now.map.parts.retain(|part| part.name.as_str() != "crate:a");
    let found = between((&before, CODE), (&now, CODE), &[('D', "a.rs")]);
    assert_eq!(found.parts[0].state, PartState::Removed);
    let now = made(CODE, IN, &[], false);
    let found = between((&before, CODE), (&now, CODE), &[('D', "a.rs")]);
    assert_eq!(paths(&found.urls), ["/in"]);
    assert_eq!(found.lost.len(), 1);
}

/// A template of a Rails app has the address of its page, and no reader
/// follows it: the numbers of the comment are the ones of the picture.
#[test]
fn a_page_that_no_reader_follows_is_no_url() {
    let mut map = made(CODE, IN, &[], false);
    map.map.parts[0].pages = vec![Page {
        label: "/books/index".to_owned(),
        pattern: "rails-view".to_owned(),
        place: Place::file("a.rs"),
    }];
    let found = between((&map, CODE), (&map, CODE), &[('M', "a.rs")]);
    assert_eq!((found.total, found.new.len()), (1, 0));
}
