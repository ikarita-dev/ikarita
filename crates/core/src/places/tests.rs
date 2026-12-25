//! The worked examples of 08b with their exact numbers, and the rules of
//! the places on small pictures.

mod bands;
mod cases;
mod checks;
mod generated;
mod holder;
mod now;
mod numbers;

use ikarita_model::FactKind;

use super::{Direction, LevelPlaces, places};
use crate::levels::{Level, levels};
use crate::tests::maps::{MapMaker, shop};

/// The map of `example-shop` before (08b): one more crate,
/// `shop-legacy-export`, that uses `shop-store`.
fn shop_before() -> MapMaker {
    shop().part("crate:shop-legacy-export", None).uses(
        "crate:shop-legacy-export",
        "crate:shop-store",
        FactKind::CargoDependency,
    )
}

fn level<'a>(all: &'a [Level], open: Option<&str>) -> &'a Level {
    all.iter()
        .find(|level| level.open.as_ref().map(|name| name.as_str()) == open)
        .unwrap_or_else(|| panic!("no level {open:?}"))
}

/// The rows of the places: for each row, "part x" of each box, left to
/// right, with the y of the row. The box of the open part is `(open)`.
pub(super) fn rows(placed: &LevelPlaces) -> Vec<(String, Vec<String>)> {
    let mut rows: Vec<(String, Vec<String>)> = vec![(String::new(), Vec::new()); placed.row_count];
    if let Some(open) = &placed.open_part {
        rows[open_row(placed)] = (open.y.to_string(), vec![format!("(open) {}", open.x)]);
    }
    for item in &placed.boxes {
        let short = item.part.as_str().rsplit([':', '/']).next().unwrap_or("");
        rows[item.row].0 = item.y.to_string();
        rows[item.row].1.push(format!("{short} {}", item.x));
    }
    rows
}

/// The row of the box of the open part: the one row with no box.
fn open_row(placed: &LevelPlaces) -> usize {
    (0..placed.row_count)
        .find(|row| placed.boxes.iter().all(|item| item.row != *row))
        .unwrap_or(0)
}

fn line<'a>(placed: &'a LevelPlaces, from: &str, to: &str) -> &'a super::LinePlace {
    placed
        .lines
        .iter()
        .find(|line| line.from.as_str() == from && line.to.as_str() == to)
        .unwrap_or_else(|| panic!("no line {from} -> {to}"))
}

/// The route of a line as "path | x y direction".
fn route(placed: &LevelPlaces, from: &str, to: &str) -> String {
    let line = line(placed, from, to);
    format!(
        "{} | {} {} {}",
        line.path,
        line.arrow.x,
        line.arrow.y,
        line.arrow.direction.as_str()
    )
}

fn row(y: &str, boxes: &[&str]) -> (String, Vec<String>) {
    (
        y.to_owned(),
        boxes.iter().map(|item| (*item).to_owned()).collect(),
    )
}

#[test]
fn level_1_of_example_shop_with_the_compared_point_is_the_worked_example() {
    let now = shop().build();
    let before = shop_before().build();
    let all = levels(&now, Some(&before));
    let placed = places(&level(&all, None).picture());
    assert_eq!((placed.width, placed.height), (978, 606));
    assert_eq!(placed.row_count, 4);
    assert_eq!(
        rows(&placed),
        vec![
            row(
                "30",
                &["shop-admin 30", "shop-cli 268", "shop-api 506", "sync 744"]
            ),
            row(
                "180",
                &["shop-store 149", "shop-notify 387", "shop-core 625"]
            ),
            row("330", &["shop-production 268", "shop-files 506"]),
            row("480", &["shop-legacy-export 387"]),
        ]
    );
    assert_eq!(
        route(&placed, "crate:shop-notify", "crate:shop-core"),
        "M591 228L618 228 | 625 228 right"
    );
    assert_eq!(
        route(&placed, "crate:shop-store", "crate:shop-core"),
        "M309.1 180C309.1 154 707.6 147 707.6 173 | 707.6 180 down"
    );
    assert_eq!(
        route(&placed, "crate:shop-api", "r2:shop-files"),
        "M627.4 126C627.4 149 608 149 608 172L608 284C608 303.5 646.8 303.5 646.8 323 \
         | 646.8 330 down"
    );
    assert_eq!(
        route(&placed, "crate:shop-legacy-export", "crate:shop-store"),
        "M199.3 283C199.3 302.5 251 302.5 251 322L251 434C251 457 489 457 489 480 \
         | 199.3 276 up"
    );
    let legacy = placed
        .boxes
        .iter()
        .find(|item| item.part.as_str() == "crate:shop-legacy-export")
        .map(|item| (item.removed, item.change_only));
    assert_eq!(legacy, Some((true, true)));
    assert!(placed.frame.is_none() && placed.open_part.is_none());
}

#[test]
fn level_1_of_example_shop_with_no_compared_point_has_the_same_rows_of_now() {
    let placed = places(&level(&levels(&shop().build(), None), None).picture());
    assert_eq!((placed.width, placed.height), (978, 456));
    assert_eq!(placed.row_count, 3);
    let compared =
        places(&level(&levels(&shop().build(), Some(&shop_before().build())), None).picture());
    assert_eq!(rows(&placed)[..], rows(&compared)[..3]);
}

#[test]
fn the_inside_of_shop_api_is_the_worked_example() {
    let all = levels(&shop().build(), None);
    let placed = places(&level(&all, Some("crate:shop-api")).picture());
    assert_eq!((placed.width, placed.height), (850, 608));
    let frame = placed.frame.expect("a frame");
    let frame = [
        frame.x,
        frame.y,
        frame.width,
        frame.height,
        frame.height_now,
    ]
    .map(|n| n.to_string());
    assert_eq!(frame, ["45", "16", "760", "438", "438"]);
    let open = placed.open_part.as_ref().expect("the box of the open part");
    assert_eq!(
        (open.x.to_string(), open.y.to_string()),
        ("59".into(), "30".into())
    );
    assert_eq!(
        rows(&placed),
        vec![
            row("30", &["(open) 59"]),
            row("180", &["mcp 204", "routes 442"]),
            row("330", &["auth 85", "error 323", "state 561"]),
            row(
                "524",
                &[
                    "shop-core 30",
                    "shop-notify 236",
                    "shop-files 442",
                    "shop-store 648"
                ]
            ),
        ]
    );
    assert_eq!(
        route(&placed, "module:shop-api::state", "crate:shop-store"),
        "M663 426L663 446L663 462C663 489.5 734 489.5 734 517 | 734 524 down"
    );
}

#[test]
fn a_cycle_is_the_worked_example() {
    let map = MapMaker::new()
        .tops(&["crate:a", "crate:b"])
        .uses("crate:a", "crate:b", FactKind::CargoDependency)
        .uses("crate:b", "crate:a", FactKind::CargoDependency)
        .build();
    let placed = places(&level(&levels(&map, None), None).picture());
    assert_eq!((placed.width, placed.height), (264, 306));
    assert_eq!(
        rows(&placed),
        vec![row("30", &["a 30"]), row("180", &["b 30"])]
    );
    assert_eq!(
        route(&placed, "crate:a", "crate:b"),
        "M93.2 126L93.2 173 | 93.2 180 down"
    );
    assert_eq!(
        route(&placed, "crate:b", "crate:a"),
        "M170.8 133L170.8 180 | 170.8 126 up"
    );
    assert_eq!(
        line(&placed, "crate:b", "crate:a").arrow.direction,
        Direction::Up
    );
}

/// The rows of the boxes of now of the band `code` or `store` of the
/// places, each sorted.
fn rows_of_places(placed: &LevelPlaces) -> Vec<Vec<String>> {
    let mut rows: std::collections::BTreeMap<usize, Vec<String>> =
        std::collections::BTreeMap::new();
    for item in &placed.boxes {
        if !item.change_only
            && !item.removed
            && matches!(
                item.band,
                crate::levels::Band::Code | crate::levels::Band::Store
            )
        {
            rows.entry(item.row)
                .or_default()
                .push(item.part.as_str().to_owned());
        }
    }
    rows.into_values()
        .map(|mut row| {
            row.sort();
            row
        })
        .collect()
}

#[test]
fn the_rows_alone_are_the_rows_of_the_places() {
    let now = shop().build();
    let before = shop_before().build();
    let mut wide = MapMaker::new().tops(&["crate:a"]);
    let names: Vec<String> = (0..40).map(|n| format!("module:a::m{n:02}")).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    wide = wide.inside("crate:a", &refs);
    for n in 0..39 {
        wide = wide.uses(&names[n], &names[(n * 7 + 3) % 40], FactKind::UseLine);
    }
    let wide = wide.build();
    for (map, compared) in [(&now, None), (&now, Some(&before)), (&wide, None)] {
        for level in levels(map, compared) {
            let picture = level.picture();
            let alone: Vec<Vec<String>> = super::code_rows(&picture)
                .into_iter()
                .map(|row| {
                    let mut row: Vec<String> =
                        row.iter().map(|name| name.as_str().to_owned()).collect();
                    row.sort();
                    row
                })
                .collect();
            assert_eq!(alone, rows_of_places(&places(&picture)), "{:?}", level.open);
        }
    }
}
