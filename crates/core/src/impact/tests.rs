//! The impact table of 07d on `example-shop`, and its other cases: a
//! cycle, the open part, a removed part and an outside box.

use ikarita_model::FactKind;

use super::{Impact, ImpactMark, impact, impact_of};
use crate::levels::{Level, levels};
use crate::tests::maps::{MapMaker, shop, stable};

use ImpactMark::{UsedByDirect, UsedByIndirect, UsesDirect, UsesIndirect};

fn level<'a>(all: &'a [Level], open: Option<&str>) -> &'a Level {
    all.iter()
        .find(|level| level.open.as_ref().map(|name| name.as_str()) == open)
        .expect("the level")
}

fn boxes(impact: &Impact) -> Vec<(&str, ImpactMark)> {
    impact
        .boxes
        .iter()
        .map(|(part, mark)| (part.as_str(), *mark))
        .collect()
}

fn lines(impact: &Impact) -> Vec<(&str, &str, ImpactMark)> {
    impact
        .lines
        .iter()
        .map(|(from, to, mark)| (from.as_str(), to.as_str(), *mark))
        .collect()
}

#[test]
fn the_impact_table_of_07d_on_level_1_of_example_shop() {
    let all = levels(&shop().build(), None);
    let one = level(&all, None);
    let store = impact_of(one, &stable("crate:shop-store"));
    assert_eq!(
        boxes(&store),
        [
            ("crate:shop-admin", UsedByDirect),
            ("crate:shop-api", UsedByDirect),
            ("crate:shop-cli", UsedByDirect),
            ("crate:shop-core", UsesDirect),
            ("d1:shop-production", UsesDirect),
            ("r2:shop-files", UsesDirect),
        ]
    );
    let d1 = impact_of(one, &stable("d1:shop-production"));
    assert_eq!(
        boxes(&d1),
        [
            ("crate:shop-admin", UsedByIndirect),
            ("crate:shop-api", UsedByIndirect),
            ("crate:shop-cli", UsedByIndirect),
            ("crate:shop-store", UsedByDirect),
        ]
    );
    assert_eq!(
        lines(&d1),
        [
            ("crate:shop-admin", "crate:shop-store", UsedByIndirect),
            ("crate:shop-api", "crate:shop-store", UsedByIndirect),
            ("crate:shop-cli", "crate:shop-store", UsedByIndirect),
            ("crate:shop-store", "d1:shop-production", UsedByDirect),
        ]
    );
}

#[test]
fn a_cycle_takes_the_tie_rules() {
    let all = levels(&shop().build(), None);
    let core = level(&all, Some("crate:shop-core"));
    let order = impact_of(core, &stable("module:shop-core::order"));
    // pricing is used and uses order, both direct: "used by".
    assert_eq!(boxes(&order), [("module:shop-core::pricing", UsedByDirect)]);
    assert_eq!(
        lines(&order),
        [
            (
                "module:shop-core::order",
                "module:shop-core::pricing",
                UsesDirect
            ),
            (
                "module:shop-core::pricing",
                "module:shop-core::order",
                UsedByDirect
            ),
        ]
    );
    // A direct and an indirect: the direct one wins.
    let map = MapMaker::new()
        .tops(&["crate:a", "crate:b", "crate:c"])
        .uses("crate:a", "crate:b", FactKind::CargoDependency)
        .uses("crate:b", "crate:c", FactKind::CargoDependency)
        .uses("crate:c", "crate:a", FactKind::Path)
        .build();
    let all = levels(&map, None);
    let a = impact_of(level(&all, None), &stable("crate:a"));
    assert_eq!(
        boxes(&a),
        [("crate:b", UsesDirect), ("crate:c", UsedByDirect)]
    );
    assert_eq!(
        lines(&a),
        [
            ("crate:a", "crate:b", UsesDirect),
            ("crate:b", "crate:c", UsedByIndirect),
            ("crate:c", "crate:a", UsedByDirect),
        ]
    );
}

#[test]
fn the_open_part_as_the_selected_part_marks_the_outside_boxes() {
    let all = levels(&shop().build(), None);
    let api = level(&all, Some("crate:shop-api"));
    let open = impact_of(api, &stable("crate:shop-api"));
    assert_eq!(
        boxes(&open),
        [
            ("crate:shop-core", UsesDirect),
            ("crate:shop-notify", UsesDirect),
            ("crate:shop-store", UsesDirect),
            ("r2:shop-files", UsesDirect),
        ]
    );
    // Each marked line goes to an outside box; a line between two seeds
    // has no mark.
    assert!(
        lines(&open)
            .iter()
            .all(|(_, to, mark)| *mark == UsesDirect && !to.starts_with("module:"))
    );
}

#[test]
fn a_selected_outside_box_and_a_removed_part() {
    let all = levels(&shop().build(), None);
    let api = level(&all, Some("crate:shop-api"));
    let core = impact_of(api, &stable("crate:shop-core"));
    assert_eq!(
        boxes(&core),
        [
            ("module:shop-api::mcp", UsedByDirect),
            ("module:shop-api::routes", UsedByDirect),
        ]
    );
    // An indirect "uses" through a part of the level.
    let mcp = impact_of(api, &stable("module:shop-api::mcp"));
    assert!(boxes(&mcp).contains(&("crate:shop-store", UsesIndirect)));
    // With a compared map, a removed box has no impact and no mark.
    let before = shop().tops(&["crate:old"]).uses(
        "crate:old",
        "crate:shop-store",
        FactKind::CargoDependency,
    );
    let all = levels(&shop().build(), Some(&before.build()));
    let one = level(&all, None);
    let old = impact_of(one, &stable("crate:old"));
    assert!(old.boxes.is_empty() && old.lines.is_empty());
    let store = impact_of(one, &stable("crate:shop-store"));
    assert!(!boxes(&store).iter().any(|(part, _)| *part == "crate:old"));
    let chosen = impact(&all);
    let first: Vec<&str> = chosen[0]
        .selected
        .iter()
        .map(|item| item.part.as_str())
        .collect();
    assert_eq!(first.len(), 9);
    assert!(!first.contains(&"crate:old"));
    // The open part is selectable on its own level.
    assert!(
        chosen[1]
            .selected
            .iter()
            .any(|item| item.part.as_str() == "crate:shop-api")
    );
}

#[test]
fn a_box_of_the_change_view_only_is_not_selectable() {
    let now = MapMaker::new()
        .tops(&["crate:a", "crate:b"])
        .inside("crate:a", &["module:a::x"]);
    let before = now
        .clone()
        .uses("module:a::x", "crate:b", FactKind::UseLine);
    let all = levels(&now.build(), Some(&before.build()));
    let chosen = impact(&all);
    let a: Vec<&str> = chosen[1]
        .selected
        .iter()
        .map(|item| item.part.as_str())
        .collect();
    assert_eq!(a, ["crate:a", "module:a::x"]);
    let b = impact_of(level(&all, Some("crate:a")), &stable("crate:b"));
    assert!(b.boxes.is_empty() && b.lines.is_empty());
}
