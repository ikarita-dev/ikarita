//! The cases of 07f on made maps: each rule of the change of 07c.

use ikarita_model::{EntryPoint, FactKind, Interface, Map, Page, Place};

use super::{Change, Counts, Mark, NewOrRemoved, PartChangeKind, change};
use crate::build::CoreMap;
use crate::content::{FileHash, PartContent};
use crate::tests::maps::{MapMaker, described, shop};

/// The map with one file of hash "h" for each code part.
fn core(map: Map) -> CoreMap {
    let contents = map
        .parts
        .iter()
        .map(|part| PartContent {
            part: part.name.clone(),
            files: if part.kind.is_data_store() {
                Vec::new()
            } else {
                vec![FileHash {
                    path: part.code.path.clone(),
                    sha256: "h".to_owned(),
                }]
            },
            span: None,
        })
        .collect();
    CoreMap { map, contents }
}

/// The same map, with a different hash of the file of one part.
fn edited(mut made: CoreMap, part: &str) -> CoreMap {
    for content in &mut made.contents {
        if content.part.as_str() == part {
            content.files[0].sha256 = "other".to_owned();
        }
    }
    made
}

fn of<'a>(data: &'a Change, part: &str) -> Option<&'a super::PartChange> {
    data.parts.iter().find(|item| item.part.as_str() == part)
}

fn kind(data: &Change, part: &str) -> (Option<PartChangeKind>, bool, bool) {
    of(data, part).map_or((None, false, false), |item| {
        (
            item.change,
            item.changed_inside,
            item.description_not_updated,
        )
    })
}

fn level<'a>(data: &'a Change, open: Option<&str>) -> &'a super::LevelChange {
    data.levels
        .iter()
        .find(|level| level.open.as_ref().map(|name| name.as_str()) == open)
        .expect("the level")
}

fn marks(data: &Change, open: Option<&str>) -> Vec<(String, Mark)> {
    level(data, open)
        .boxes
        .iter()
        .map(|item| (item.part.to_string(), item.mark))
        .collect()
}

fn line_changes(data: &Change, open: Option<&str>) -> Vec<String> {
    level(data, open)
        .lines
        .iter()
        .map(|line| format!("{} -> {} {}", line.from, line.to, line.change.as_str()))
        .collect()
}

use PartChangeKind::{Changed, New, Removed};

#[test]
fn new_removed_changed_and_changed_inside() {
    let before = MapMaker::new()
        .tops(&["crate:a", "crate:b", "crate:old"])
        .inside("crate:a", &["module:a::x", "module:a::y"])
        .inside("module:a::x", &["module:a::x::deep"])
        .inside("crate:old", &["module:old::inner"]);
    let now = before
        .clone()
        .without("crate:old")
        .without("module:old::inner")
        .tops(&["crate:fresh"])
        .inside("crate:fresh", &["module:fresh::inner"]);
    let now = edited(edited(core(now.build()), "module:a::x::deep"), "crate:b");
    let data = change(&now, &core(before.build()));
    // A new part of now that contains a new part: changedInside by the
    // letter of 07c. A removed part is not a part of now: no flag.
    assert_eq!(kind(&data, "crate:fresh"), (Some(New), true, false));
    // Case 2: each part inside a new part is new, inside a removed part
    // removed.
    assert_eq!(
        kind(&data, "module:fresh::inner"),
        (Some(New), false, false)
    );
    assert_eq!(kind(&data, "crate:old"), (Some(Removed), false, false));
    assert_eq!(
        kind(&data, "module:old::inner"),
        (Some(Removed), false, false)
    );
    // Only inside: change null, at each depth.
    assert_eq!(kind(&data, "crate:a"), (None, true, false));
    assert_eq!(kind(&data, "module:a::x"), (None, true, false));
    assert_eq!(kind(&data, "module:a::y"), (None, false, false));
    assert!(of(&data, "module:a::y").is_none());
    // A changed file, a description that is the same: not updated.
    assert_eq!(kind(&data, "crate:b"), (Some(Changed), false, true));
    let names: Vec<&str> = data
        .removed_parts
        .iter()
        .map(|part| part.name.as_str())
        .collect();
    assert_eq!(names, ["crate:old", "module:old::inner"]);
    let parts: Vec<&str> = data.parts.iter().map(|part| part.part.as_str()).collect();
    let mut sorted = parts.clone();
    sorted.sort_unstable();
    assert_eq!(parts, sorted);
}

#[test]
fn changed_and_changed_inside_together_and_a_moved_part() {
    let before = MapMaker::new()
        .tops(&["crate:a"])
        .inside("crate:a", &["module:a::x"]);
    let now = before.clone().with("crate:a", |part| {
        part.description = described("A newer text.");
    });
    let now = edited(core(now.build()), "module:a::x");
    let data = change(&now, &core(before.build()));
    // The description changed, so it is updated.
    assert_eq!(kind(&data, "crate:a"), (Some(Changed), true, false));
    // A part whose parent is different is changed.
    let before = MapMaker::new()
        .tops(&["go-module:a", "go-module:a/b"])
        .inside("go-module:a", &["go-package:a/b/c"]);
    let now = MapMaker::new()
        .tops(&["go-module:a", "go-module:a/b"])
        .inside("go-module:a/b", &["go-package:a/b/c"]);
    let data = change(&core(now.build()), &core(before.build()));
    assert_eq!(
        kind(&data, "go-package:a/b/c"),
        (Some(Changed), false, true)
    );
    // Contained in before and in now: both containers.
    assert!(kind(&data, "go-module:a").1);
    assert!(kind(&data, "go-module:a/b").1);
}

#[test]
fn places_and_relations_do_not_change_a_part() {
    let before = MapMaker::new().tops(&["crate:a", "crate:b"]).uses(
        "crate:a",
        "crate:b",
        FactKind::CargoDependency,
    );
    let now = MapMaker::new()
        .tops(&["crate:a", "crate:b"])
        .with("crate:a", |part| {
            if let Some(description) = &mut part.description
                && let Some(text) = &mut description.doc_comment
            {
                text.place = Place::line("src/lib.rs", 4);
                text.last_line = 4;
            }
        });
    let data = change(&core(now.build()), &core(before.build()));
    assert!(data.parts.is_empty());
    assert_eq!(line_changes(&data, None), ["crate:a -> crate:b removed"]);
    // Removed line between two parts of now: no part mark.
    assert!(marks(&data, None).is_empty());
}

#[test]
fn description_not_updated_follows_its_three_rules() {
    let before = MapMaker::new()
        .tops(&["crate:a", "crate:b", "crate:c"])
        .inside("crate:c", &["module:c::x"])
        .with("crate:b", |part| part.description = None);
    let now = before.clone().tops(&["crate:new"]);
    let now = edited(
        edited(edited(core(now.build()), "crate:a"), "crate:b"),
        "module:c::x",
    );
    let data = change(&now, &core(before.build()));
    assert_eq!(kind(&data, "crate:a"), (Some(Changed), false, true));
    // No description: no mark.
    assert_eq!(kind(&data, "crate:b"), (Some(Changed), false, false));
    // Only changed inside, and new: no mark.
    assert_eq!(kind(&data, "crate:c"), (None, true, false));
    assert_eq!(kind(&data, "crate:new"), (Some(New), false, false));
}

#[test]
fn entry_points_and_pages_new_and_removed() {
    let point = |label: &str, line: u32| EntryPoint {
        interface: Interface::Rest,
        label: label.to_owned(),
        pattern: "axum-route".to_owned(),
        place: Place::line("src/lib.rs", line),
    };
    let page = Page {
        label: "pages/a.html".to_owned(),
        pattern: "askama-template".to_owned(),
        place: Place::line("src/lib.rs", 9),
    };
    let before = MapMaker::new().tops(&["crate:a"]).with("crate:a", |part| {
        part.entry_points = vec![point("GET /a", 3), point("GET /old", 5)];
    });
    let now = MapMaker::new().tops(&["crate:a"]).with("crate:a", |part| {
        // GET /a moved two lines down: the same item.
        part.entry_points = vec![point("GET /a", 5), point("POST /new", 7)];
        part.pages = vec![page.clone()];
    });
    let data = change(&core(now.clone().build()), &core(before.build()));
    let item = of(&data, "crate:a").expect("crate:a changed");
    assert_eq!(item.change, Some(Changed));
    let points: Vec<(String, NewOrRemoved, Option<u32>)> = item
        .entry_points
        .iter()
        .map(|change| {
            (
                change.item.label.clone(),
                change.change,
                change.item.place.line,
            )
        })
        .collect();
    assert_eq!(
        points,
        [
            ("GET /old".to_owned(), NewOrRemoved::Removed, Some(5)),
            ("POST /new".to_owned(), NewOrRemoved::New, Some(7)),
        ]
    );
    assert_eq!(item.pages.len(), 1);
    assert_eq!(item.pages[0].change, NewOrRemoved::New);
    // A new part lists no item change.
    let renamed = now.clone().without("crate:a").tops(&["crate:b"]);
    let data = change(&core(renamed.build()), &core(now.build()));
    assert!(
        data.parts
            .iter()
            .all(|part| part.entry_points.is_empty() && part.pages.is_empty())
    );
}

#[test]
fn a_removed_data_store_whose_binding_is_still_written() {
    let before = MapMaker::new()
        .tops(&["crate:app", "crate:data", "kv:SESSIONS"])
        .inside("crate:data", &["module:data::cache"])
        .uses("crate:app", "crate:data", FactKind::CargoDependency)
        .uses("module:data::cache", "kv:SESSIONS", FactKind::Binding);
    let now = before.clone().without("kv:SESSIONS");
    let data = change(&core(now.build()), &core(before.build()));
    assert_eq!(
        marks(&data, None),
        [
            ("crate:data".to_owned(), Mark::MayBeAffected),
            ("kv:SESSIONS".to_owned(), Mark::Removed),
        ]
    );
    assert_eq!(
        line_changes(&data, None),
        ["crate:data -> kv:SESSIONS removed"]
    );
    // The mark is direct only: app uses data, and has no mark.
    assert_eq!(
        marks(&data, Some("crate:data")),
        [
            ("kv:SESSIONS".to_owned(), Mark::Removed),
            ("module:data::cache".to_owned(), Mark::MayBeAffected),
        ]
    );
}

#[test]
fn a_line_that_keeps_one_relation_and_a_new_level() {
    let before = MapMaker::new()
        .tops(&["crate:app", "crate:data"])
        .inside("crate:app", &["module:app::jobs"])
        .uses("module:app::jobs", "crate:data", FactKind::UseLine);
    let now = before
        .clone()
        .without_relation("module:app::jobs", "crate:data")
        .inside("module:app::jobs", &["module:app::jobs::sweep"])
        .uses("module:app::jobs::sweep", "crate:data", FactKind::UseLine);
    let data = change(&core(now.build()), &core(before.build()));
    // jobs -> data: other relations behind it, but one in each map.
    assert!(line_changes(&data, Some("crate:app")).is_empty());
    assert!(line_changes(&data, None).is_empty());
    // The level of jobs is new: each of its lines is new.
    assert_eq!(
        line_changes(&data, Some("module:app::jobs")),
        ["module:app::jobs::sweep -> crate:data new"]
    );
}

#[test]
fn may_be_affected_on_an_outside_box_and_the_counts() {
    let before = MapMaker::new()
        .tops(&["crate:a", "crate:b", "crate:c", "d1:db"])
        .inside("crate:a", &["module:a::x", "module:a::y"])
        .uses("module:a::x", "crate:b", FactKind::UseLine)
        .uses("crate:c", "module:a::y", FactKind::Path)
        .uses("module:a::y", "d1:db", FactKind::Binding)
        .uses("crate:a", "crate:b", FactKind::CargoDependency)
        .uses("crate:c", "crate:a", FactKind::CargoDependency);
    let now = edited(
        edited(core(before.clone().build()), "crate:b"),
        "module:a::y",
    );
    let data = change(&now, &core(before.build()));
    let inside = Some("crate:a");
    assert_eq!(
        marks(&data, inside),
        [
            ("crate:b".to_owned(), Mark::Changed),
            ("crate:c".to_owned(), Mark::MayBeAffected),
            ("d1:db".to_owned(), Mark::MayBeAffected),
            ("module:a::x".to_owned(), Mark::MayBeAffected),
            ("module:a::y".to_owned(), Mark::Changed),
        ]
    );
    // The box of the open part does not count; the outside boxes do.
    assert_eq!(
        level(&data, inside).counts,
        Counts {
            new: 0,
            changed: 2,
            removed: 0,
            may_be_affected: 3,
        }
    );
    // On level 1, a has a change mark (inside), so it is never affected.
    assert_eq!(
        marks(&data, None),
        [
            ("crate:a".to_owned(), Mark::Changed),
            ("crate:b".to_owned(), Mark::Changed),
            ("crate:c".to_owned(), Mark::MayBeAffected),
            ("d1:db".to_owned(), Mark::MayBeAffected),
        ]
    );
}

#[test]
fn the_same_map_has_no_change() {
    let made = core(shop().build());
    let data = change(&made, &made);
    assert!(data.parts.is_empty() && data.removed_parts.is_empty());
    assert!(
        data.levels
            .iter()
            .all(|level| level.boxes.is_empty() && level.lines.is_empty())
    );
    assert_eq!(data.levels.len(), 6);
}
