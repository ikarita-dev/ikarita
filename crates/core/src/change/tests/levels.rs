//! The cases of 07f on the levels: a removed data store, a line that keeps
//! a relation, a new level, "may be affected" and the counts.

use ikarita_model::FactKind;

use super::super::{Counts, Mark};
use super::{change, core, edited, level, line_changes, marks};
use crate::tests::maps::MapMaker;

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
