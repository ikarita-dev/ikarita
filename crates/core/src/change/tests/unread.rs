//! A manifest that only one of the two maps could not read (D1013): the change
//! never says that its parts are gone, or that they are new.

use ikarita_model::{EntryPoint, FactKind, Interface, Part, Place, Unread};

use super::{Change, NewOrRemoved, PartChangeKind, change, core, edited, kind, level, of};
use crate::build::CoreMap;
use crate::change::comparable;
use crate::tests::maps::MapMaker;

fn code(path: &'static str, label: &'static str) -> impl FnOnce(&mut Part) {
    move |part| {
        part.code = Place::file(path);
        part.entry_points = vec![EntryPoint {
            interface: Interface::Rest,
            label: label.to_owned(),
            pattern: label.to_owned(),
            place: Place::file(path),
            page: None,
        }];
    }
}

/// An app that uses a crate with a table store, and a tool beside them.
fn whole() -> MapMaker {
    MapMaker::new()
        .tops(&["crate:app", "crate:books", "crate:tool", "r2:covers"])
        .uses("crate:app", "crate:books", FactKind::CargoDependency)
        .uses("crate:books", "r2:covers", FactKind::Binding)
        .uses("crate:tool", "crate:app", FactKind::CargoDependency)
        .with("crate:app", code("app/src/main.rs", "GET /"))
        .with("crate:books", code("books/src/lib.rs", "GET /books"))
        .with("crate:tool", code("tool/src/main.rs", "GET /tool"))
}

/// The same code when `books/Cargo.toml` is broken: the app has the address of
/// the crate no more.
fn broken() -> CoreMap {
    let map = whole().without("crate:books").without("r2:covers");
    let mut made = core(map.build());
    made.unread = vec![Unread::because("books/Cargo.toml", Some(3), "x")];
    made
}

fn says_nothing(change: &Change) {
    assert!(
        change.removed_parts.is_empty(),
        "{:?}",
        change.removed_parts
    );
    assert!(change.parts.is_empty(), "{:?}", change.parts);
    for level in &change.levels {
        assert!(
            level.boxes.is_empty() && level.lines.is_empty(),
            "{level:?}"
        );
    }
}

fn between(before: &CoreMap, now: &CoreMap) -> Change {
    change(now, &comparable(now, before))
}

#[test]
fn a_manifest_that_breaks_removes_no_part_and_its_repair_adds_none() {
    let whole = core(whole().build());
    says_nothing(&between(&whole, &broken()));
    says_nothing(&between(&broken(), &whole));
    // With no word about the file, the parts are gone: the test is not empty.
    assert_eq!(change(&broken(), &whole).removed_parts.len(), 2);
}

#[test]
fn a_real_change_beside_the_broken_manifest_shows() {
    let whole = core(whole().build());
    let now = edited(broken(), "crate:app");
    let found = between(&whole, &now);
    assert_eq!(kind(&found, "crate:app").0, Some(PartChangeKind::Changed));
    assert!(found.removed_parts.is_empty());
    // A part that is gone in another folder is gone.
    let mut now = broken();
    now.map
        .parts
        .retain(|part| part.name.as_str() != "crate:tool");
    now.map
        .relations
        .retain(|own| own.from.as_str() != "crate:tool");
    let found = between(&whole, &now);
    let names: Vec<&str> = found
        .removed_parts
        .iter()
        .map(|own| own.name.as_str())
        .collect();
    assert_eq!(names, ["crate:tool"]);
    let lines = &level(&found, None).lines;
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].change, NewOrRemoved::Removed);
}

#[test]
fn a_file_that_both_maps_could_not_read_changes_nothing_in_the_comparison() {
    let (before, mut now) = (broken(), broken());
    let gone = whole()
        .without("crate:books")
        .without("r2:covers")
        .without("crate:tool");
    now.map = gone.build();
    now.contents.retain(|own| own.part.as_str() != "crate:tool");
    let found = between(&before, &now);
    assert_eq!(found.removed_parts.len(), 1);
}

#[test]
fn an_address_that_another_part_gives_is_not_removed_with_it() {
    let mut before = core(whole().build());
    let app = |made: &mut CoreMap| {
        let mut parts = made.map.parts.iter_mut();
        let app = parts.find(|part| part.name.as_str() == "crate:app");
        let app = app.expect("the app");
        let mut more = app.entry_points[0].clone();
        more.label = "GET /books".to_owned();
        more.place = Place::line("app/src/main.rs", 9);
        app.entry_points.push(more);
    };
    app(&mut before);
    says_nothing(&between(&before, &broken()));
    says_nothing(&between(&broken(), &before));
    assert!(of(&change(&broken(), &before), "crate:app").is_some());
}

#[test]
fn a_template_of_new_projects_is_no_reason() {
    let whole = core(whole().build());
    let mut now = broken();
    now.unread[0].template = true;
    assert_eq!(between(&whole, &now).removed_parts.len(), 2);
}
