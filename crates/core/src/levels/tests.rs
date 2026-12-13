//! The levels of 07b on the parts and relations of `example-shop`, and the
//! pictures with a compared map.

use ikarita_model::FactKind;

use super::{Band, Level, LevelFacts, home_open, levels};
use crate::tests::maps::{MapMaker, shop, stable};

fn level<'a>(all: &'a [Level], open: Option<&str>) -> &'a Level {
    all.iter()
        .find(|level| level.open.as_ref().map(|name| name.as_str()) == open)
        .unwrap_or_else(|| panic!("no level {open:?}"))
}

/// The lines of a level as "from -> to", with a `removed` mark.
fn lines(level: &Level) -> Vec<String> {
    level
        .lines
        .iter()
        .map(|line| {
            let mark = if line.removed { " (removed)" } else { "" };
            format!("{} -> {}{mark}", line.from, line.to)
        })
        .collect()
}

fn has_line(level: &Level, from: &str, to: &str) -> bool {
    level
        .lines
        .iter()
        .any(|line| line.from.as_str() == from && line.to.as_str() == to)
}

fn band(level: &Level, part: &str) -> Option<(Band, bool)> {
    level
        .boxes
        .iter()
        .find(|item| item.part.as_str() == part)
        .map(|item| (item.band, item.removed))
}

#[test]
fn the_levels_are_level_1_then_each_part_with_parts_inside_by_name() {
    let all = levels(&shop().build(), None);
    let opens: Vec<Option<String>> = all
        .iter()
        .map(|level| level.open.as_ref().map(ToString::to_string))
        .collect();
    let expected = [
        None,
        Some("crate:shop-api"),
        Some("crate:shop-core"),
        Some("crate:shop-store"),
        Some("go-module:tools/sync"),
        Some("module:shop-api::routes"),
    ];
    let expected: Vec<Option<String>> = expected.iter().map(|o| o.map(str::to_owned)).collect();
    assert_eq!(opens, expected);
}

#[test]
fn level_1_of_example_shop_has_9_parts_and_12_relations() {
    let all = levels(&shop().build(), None);
    let one = level(&all, None);
    assert_eq!(
        one.facts,
        LevelFacts {
            parts: 9,
            relations: 12,
            outside: 0,
            no_description: 1,
        }
    );
    assert!(one.boxes.iter().all(|item| !item.band.is_outside()));
    assert_eq!(band(one, "d1:shop-production"), Some((Band::Store, false)));
    assert_eq!(band(one, "crate:shop-api"), Some((Band::Code, false)));
}

#[test]
fn the_box_of_a_part_follows_the_table_of_07b() {
    let all = levels(&shop().build(), None);
    let api = level(&all, Some("crate:shop-api"));
    // module:shop-api::routes::orders -> crate:shop-core shows from routes.
    assert!(has_line(api, "module:shop-api::routes", "crate:shop-core"));
    // r2:shop-files is outside the level of shop-api, and shop-core too.
    assert_eq!(band(api, "r2:shop-files"), Some((Band::UsedByLevel, false)));
    assert_eq!(
        band(api, "crate:shop-core"),
        Some((Band::UsedByLevel, false))
    );
    // The open part has no box.
    assert_eq!(band(api, "crate:shop-api"), None);
    assert_eq!(
        band(api, "module:shop-api::routes"),
        Some((Band::Code, false))
    );
    let routes = level(&all, Some("module:shop-api::routes"));
    assert!(has_line(
        routes,
        "module:shop-api::routes::refunds",
        "module:shop-api::auth"
    ));
    assert_eq!(
        band(routes, "module:shop-api::auth"),
        Some((Band::UsedByLevel, false))
    );
    assert_eq!(
        band(routes, "crate:shop-core"),
        Some((Band::UsedByLevel, false))
    );
    // An end is P, or both ends are outside: no line.
    assert!(!has_line(
        routes,
        "module:shop-api::auth",
        "crate:shop-core"
    ));
    assert!(lines(routes).iter().all(|line| !line.contains("routes ->")));
    let one = level(&all, None);
    assert!(has_line(one, "crate:shop-api", "crate:shop-core"));
}

#[test]
fn a_line_has_its_direct_relation_and_the_count_of_the_relations_inside() {
    let all = levels(&shop().build(), None);
    let one = level(&all, None);
    let line = |from: &str, to: &str| {
        one.lines
            .iter()
            .find(|line| line.from.as_str() == from && line.to.as_str() == to)
            .expect("the line")
    };
    let api_core = line("crate:shop-api", "crate:shop-core");
    assert!(api_core.exact);
    let direct = api_core.direct.as_ref().expect("a direct relation");
    assert_eq!(direct.found.len(), 1);
    assert_eq!(direct.found[0].fact, FactKind::CargoDependency);
    assert_eq!(api_core.inside_count, 4);
    assert_eq!(api_core.behind.len(), 5);
    assert_eq!(api_core.behind[0].from, stable("crate:shop-api"));
    let store_d1 = line("crate:shop-store", "d1:shop-production");
    assert!(store_d1.exact);
    assert_eq!(store_d1.direct, None);
    assert_eq!(store_d1.inside_count, 3);
    // A line of use lines only is not exact.
    let store_level = level(&all, Some("crate:shop-store"));
    let orders_core = store_level
        .lines
        .iter()
        .find(|line| line.to.as_str() == "crate:shop-core")
        .expect("orders -> shop-core");
    assert!(!orders_core.exact);
}

#[test]
fn an_outside_part_that_uses_and_is_used_gets_uses_level() {
    let map = MapMaker::new()
        .tops(&["crate:a", "crate:b"])
        .inside("crate:a", &["module:a::x", "module:a::y"])
        .uses("module:a::x", "crate:b", FactKind::UseLine)
        .uses("crate:b", "module:a::y", FactKind::Path)
        .build();
    let all = levels(&map, None);
    let a = level(&all, Some("crate:a"));
    assert_eq!(band(a, "crate:b"), Some((Band::UsesLevel, false)));
    assert_eq!(a.facts.outside, 1);
}

#[test]
fn home_opens_the_one_code_part_of_level_1_when_it_has_a_level() {
    let one = MapMaker::new()
        .tops(&["crate:one", "d1:db"])
        .inside("crate:one", &["module:one::a"])
        .build();
    assert_eq!(home_open(&one), Some(stable("crate:one")));
    let flat = MapMaker::new().tops(&["crate:one"]).build();
    assert_eq!(home_open(&flat), None);
    assert_eq!(home_open(&shop().build()), None);
}

#[test]
fn a_compared_map_adds_removed_boxes_and_lines() {
    let now = MapMaker::new()
        .tops(&["crate:a", "crate:b"])
        .inside("crate:a", &["module:a::x"])
        .uses("crate:a", "crate:b", FactKind::CargoDependency)
        .build();
    let before = MapMaker::new()
        .tops(&["crate:a", "crate:b", "crate:old"])
        .inside("crate:a", &["module:a::x"])
        .inside("crate:b", &["module:b::gone"])
        .uses("crate:old", "crate:a", FactKind::CargoDependency)
        .uses("module:a::x", "crate:b", FactKind::UseLine)
        .uses("crate:b", "crate:a", FactKind::CargoDependency)
        .build();
    let all = levels(&now, Some(&before));
    // crate:b has a level only because the compared map has parts in it.
    let opens: Vec<String> = all
        .iter()
        .map(|level| {
            level
                .open
                .as_ref()
                .map_or("1".to_owned(), ToString::to_string)
        })
        .collect();
    assert_eq!(opens, ["1", "crate:a", "crate:b"]);
    let one = level(&all, None);
    assert_eq!(band(one, "crate:old"), Some((Band::Code, true)));
    assert_eq!(
        lines(one),
        [
            "crate:a -> crate:b",
            "crate:b -> crate:a (removed)",
            "crate:old -> crate:a (removed)",
        ]
    );
    // The counts are those of now only.
    assert_eq!(one.facts.parts, 2);
    assert_eq!(one.facts.relations, 1);
    let a = level(&all, Some("crate:a"));
    // crate:b has no line of now on the level of a: its box comes from the
    // compared map, and it is not removed.
    assert_eq!(band(a, "crate:b"), Some((Band::UsedByLevel, false)));
    // A relation to the open part itself gives no line.
    assert_eq!(band(a, "crate:old"), None);
    assert_eq!(lines(a), ["module:a::x -> crate:b (removed)"]);
    assert_eq!(a.facts.outside, 0);
    let b = level(&all, Some("crate:b"));
    assert!(b.parts.is_empty());
    assert_eq!(band(b, "module:b::gone"), Some((Band::Code, true)));
    let picture = b.picture();
    assert_eq!(picture.open, Some(stable("crate:b")));
    assert_eq!(picture.boxes.len(), b.boxes.len());
}

#[test]
fn the_band_of_a_box_of_now_uses_only_the_lines_of_now() {
    let now = MapMaker::new()
        .tops(&["crate:a", "crate:b"])
        .inside("crate:a", &["module:a::x"])
        .uses("module:a::x", "crate:b", FactKind::UseLine)
        .build();
    let before = MapMaker::new()
        .tops(&["crate:a", "crate:b"])
        .inside("crate:a", &["module:a::x"])
        .uses("crate:b", "module:a::x", FactKind::Path)
        .build();
    let all = levels(&now, Some(&before));
    let a = level(&all, Some("crate:a"));
    assert_eq!(band(a, "crate:b"), Some((Band::UsedByLevel, false)));
    assert_eq!(
        lines(a),
        ["crate:b -> module:a::x (removed)", "module:a::x -> crate:b",]
    );
}

#[test]
fn a_part_that_moved_to_a_different_level_is_removed_on_its_old_level() {
    let before = MapMaker::new()
        .tops(&["go-module:a", "go-module:a/b"])
        .inside("go-module:a", &["go-package:a/b/c", "go-package:a/d"]);
    let now = MapMaker::new()
        .tops(&["go-module:a", "go-module:a/b"])
        .inside("go-module:a", &["go-package:a/d"])
        .inside("go-module:a/b", &["go-package:a/b/c"]);
    let all = levels(&now.build(), Some(&before.build()));
    let a = level(&all, Some("go-module:a"));
    // The box of the compared map is a box of the change view only.
    assert_eq!(band(a, "go-package:a/b/c"), Some((Band::Code, true)));
    let of_now: Vec<&str> = a.boxes_of_now().map(|item| item.part.as_str()).collect();
    assert_eq!(of_now, ["go-package:a/d"]);
    let b = level(&all, Some("go-module:a/b"));
    assert_eq!(band(b, "go-package:a/b/c"), Some((Band::Code, false)));
}

#[test]
fn an_outside_box_whose_lines_are_all_removed_is_not_a_box_of_now() {
    let now = MapMaker::new()
        .tops(&["crate:a", "crate:b"])
        .inside("crate:a", &["module:a::x"]);
    let before = now
        .clone()
        .uses("module:a::x", "crate:b", FactKind::UseLine);
    let all = levels(&now.build(), Some(&before.build()));
    let a = level(&all, Some("crate:a"));
    assert_eq!(band(a, "crate:b"), Some((Band::UsedByLevel, false)));
    let of_now: Vec<&str> = a.boxes_of_now().map(|item| item.part.as_str()).collect();
    assert_eq!(of_now, ["module:a::x"]);
}
