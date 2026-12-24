//! The small cases of the places (08b, "Tests") and the rules of the
//! places on each level of `example-shop`, with and without a compared
//! point.

use std::time::{Duration, Instant};

use ikarita_model::{FactKind, Map};

use super::{level, rows, shop_before};
use crate::levels::{Band, PictureBox, PictureLine, levels};
use crate::places::checks::{problems, rows_of_now};
use crate::places::{LevelPlaces, places};
use crate::tests::maps::{MapMaker, shop, stable};

use FactKind::{CargoDependency, UseLine};

/// The places of each level, with each rule of 08b kept.
fn all_places(now: &Map, compared: Option<&Map>) -> Vec<LevelPlaces> {
    levels(now, compared)
        .iter()
        .map(|level| {
            let placed = places(&level.picture());
            let found = problems(&placed);
            assert!(found.is_empty(), "{:?}: {found:#?}", level.open);
            assert_eq!(placed, places(&level.picture()), "a second run is the same");
            placed
        })
        .collect()
}

fn find<'a>(all: &'a [LevelPlaces], open: Option<&str>) -> &'a LevelPlaces {
    all.iter()
        .find(|placed| placed.open.as_ref().map(|name| name.as_str()) == open)
        .unwrap_or_else(|| panic!("no places of {open:?}"))
}

#[test]
fn each_level_of_example_shop_keeps_the_rules_with_and_without_a_compared_point() {
    let now = shop().build();
    let alone = all_places(&now, None);
    let other = MapMaker::new()
        .tops(&["crate:shop-api", "crate:other"])
        .build();
    for compared in [shop_before().build(), other] {
        let with = all_places(&now, Some(&compared));
        // 4. The rows of now and the orders of now do not change.
        for placed in &alone {
            let open = placed.open.as_ref().map(|name| name.as_str());
            assert_eq!(
                rows_of_now(placed),
                rows_of_now(find(&with, open)),
                "{open:?}"
            );
        }
    }
}

#[test]
fn one_box_is_alone_in_the_middle() {
    let map = MapMaker::new().tops(&["crate:one"]).build();
    let all = all_places(&map, None);
    let placed = find(&all, None);
    assert_eq!(
        (placed.width, placed.height, placed.row_count),
        (264, 156, 1)
    );
    assert_eq!(
        rows(placed),
        vec![("30".to_owned(), vec!["one 30".to_owned()])]
    );
    assert!(placed.lines.is_empty());
}

#[test]
fn more_than_six_parts_of_one_rank_take_two_rows() {
    let names: Vec<String> = (1..=8).map(|n| format!("crate:p{n}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let map = MapMaker::new().tops(&names).build();
    let all = all_places(&map, None);
    let placed = find(&all, None);
    // Six boxes: 6 × 204 + 5 × 34 = 1394, and the margins.
    assert_eq!((placed.width, placed.height), (1454, 306));
    let counts: Vec<usize> = rows(placed).iter().map(|(_, row)| row.len()).collect();
    assert_eq!(counts, [6, 2]);
    assert_eq!(rows(placed)[1].1, ["p7 506", "p8 744"]);
}

#[test]
fn an_open_part_with_no_outside_part_has_its_frame_only() {
    let map = MapMaker::new()
        .tops(&["crate:c"])
        .inside("crate:c", &["module:c::a", "module:c::b"])
        .uses("module:c::a", "module:c::b", UseLine)
        .build();
    let all = all_places(&map, None);
    let placed = find(&all, Some("crate:c"));
    // The row of the open part needs 338, so W = 398.
    assert_eq!((placed.width, placed.height), (398, 456));
    let frame = placed.frame.expect("a frame");
    let frame = [
        frame.x,
        frame.y,
        frame.width,
        frame.height,
        frame.height_now,
    ];
    assert_eq!(
        frame.map(|n| n.to_string()),
        ["30", "16", "338", "438", "438"]
    );
    assert_eq!(
        rows(placed),
        vec![
            ("30".to_owned(), vec!["(open) 44".to_owned()]),
            ("180".to_owned(), vec!["a 97".to_owned()]),
            ("330".to_owned(), vec!["b 97".to_owned()]),
        ]
    );
}

#[test]
fn six_outside_parts_that_use_the_level_are_above_the_frame() {
    let mut maker = MapMaker::new()
        .tops(&["crate:core"])
        .inside("crate:core", &["module:core::a", "module:core::b"]);
    for n in 1..=6 {
        let user = format!("crate:user{n}");
        let module = if n % 2 == 0 {
            "module:core::a"
        } else {
            "module:core::b"
        };
        maker = maker
            .part(&user, None)
            .uses(&user, "crate:core", CargoDependency)
            .uses(&user, module, UseLine);
    }
    let all = all_places(&maker.build(), None);
    let placed = find(&all, Some("crate:core"));
    let bands: Vec<(usize, Band)> = placed
        .boxes
        .iter()
        .map(|item| (item.row, item.band))
        .collect();
    assert_eq!(bands.iter().filter(|(row, _)| *row == 0).count(), 6);
    assert!(
        bands
            .iter()
            .all(|(row, band)| (*row == 0) == (*band == Band::UsesLevel))
    );
    // Row 0 is 54 high; the row of the open part has 14 + 16 + growth(6).
    let open = placed.open_part.as_ref().expect("the box of the open part");
    assert_eq!(open.y.to_string(), "168");
    let frame = placed.frame.expect("a frame");
    assert_eq!(frame.y.to_string(), "154");
}

#[test]
fn a_removed_part_is_in_a_removed_row_and_does_not_move_the_parts_of_now() {
    let now = MapMaker::new()
        .tops(&["crate:a", "crate:b"])
        .uses("crate:a", "crate:b", CargoDependency)
        .build();
    let before = MapMaker::new()
        .tops(&["crate:a", "crate:b", "crate:gone"])
        .uses("crate:a", "crate:b", CargoDependency)
        .uses("crate:gone", "crate:a", CargoDependency)
        .build();
    let alone = all_places(&now, None);
    let with = all_places(&now, Some(&before));
    let (alone, with) = (find(&alone, None), find(&with, None));
    assert_eq!(rows(with)[..2], rows(alone)[..]);
    assert_eq!(rows(with)[2].1, ["gone 30"]);
    let gone = &with.boxes[2];
    assert!(gone.removed && gone.change_only && gone.row == 2);
    let line = with
        .lines
        .iter()
        .find(|line| line.removed)
        .expect("a removed line");
    assert_eq!(line.arrow.direction.as_str(), "up");
}

#[test]
fn a_removed_line_between_two_parts_of_now_keeps_their_places() {
    let now = MapMaker::new().tops(&["crate:a", "crate:b"]).build();
    let before = MapMaker::new()
        .tops(&["crate:a", "crate:b"])
        .uses("crate:a", "crate:b", CargoDependency)
        .build();
    let alone = all_places(&now, None);
    let with = all_places(&now, Some(&before));
    let (alone, with) = (find(&alone, None), find(&with, None));
    assert_eq!(rows(with), rows(alone));
    assert_eq!(with.lines.len(), 1);
    assert!(with.lines[0].removed);
    assert_eq!(with.lines[0].path, "M234 78L261 78");
}

#[test]
fn the_order_of_the_input_does_not_matter() {
    let all = levels(&shop().build(), Some(&shop_before().build()));
    for level in &all {
        let mut picture = level.picture();
        picture.boxes.reverse();
        picture.lines.reverse();
        assert_eq!(places(&picture), places(&level.picture()));
    }
}

/// A level of 500 code parts in chains of 10, each part using the next
/// one and a part of the next chain.
#[test]
fn a_level_with_500_parts_is_placed_fast() {
    let name = |n: usize| stable(&format!("crate:p{n:03}"));
    let boxes: Vec<PictureBox> = (0..500)
        .map(|n| PictureBox {
            part: name(n),
            band: if n % 50 == 49 {
                Band::Store
            } else {
                Band::Code
            },
            removed: false,
            outside: false,
        })
        .collect();
    let mut lines = Vec::new();
    for n in 0..500 {
        for to in [n + 1, n + 13] {
            if to < 500 && n % 10 != 9 && n % 50 != 49 {
                lines.push(PictureLine {
                    from: name(n),
                    to: name(to),
                    removed: false,
                });
            }
        }
    }
    let picture = crate::levels::LevelPicture {
        open: None,
        boxes,
        lines,
        path: Vec::new(),
        head: None,
        outside: Vec::new(),
        request: None,
        quiet: Vec::new(),
        holder: None,
        flow: None,
    };
    let started = Instant::now();
    let placed = places(&picture);
    let took = started.elapsed();
    assert_eq!(placed.boxes.len(), 500);
    eprintln!("the places of 500 parts took {took:?}");
    assert!(took < Duration::from_secs(2), "500 parts took {took:?}");
    assert!(problems(&placed).is_empty());
}

#[test]
fn the_worked_example_of_shop_api_keeps_the_rules() {
    let all = levels(&shop().build(), None);
    let placed = places(&level(&all, Some("crate:shop-api")).picture());
    assert!(problems(&placed).is_empty());
}

#[test]
fn the_checks_find_a_box_over_a_box_a_line_off_its_box_and_a_missing_gate() {
    let all = levels(&shop().build(), None);
    let good = places(&level(&all, Some("crate:shop-api")).picture());
    let mut over = good.clone();
    over.boxes[1].x = over.boxes[0].x;
    assert!(problems(&over).iter().any(|text| text.contains("overlaps")));
    let mut off = good.clone();
    off.lines[0].path = format!("M0 0L{} {}", off.lines[0].arrow.x, off.lines[0].arrow.y);
    assert!(
        problems(&off)
            .iter()
            .any(|text| text.contains("does not start and end"))
    );
    let mut across = good.clone();
    let first = &mut across.lines[0];
    first.path = format!("M{} 0L{} 2000", first.arrow.x, first.arrow.x);
    assert!(
        problems(&across)
            .iter()
            .any(|text| text.contains("goes through"))
    );
    let mut through = good.clone();
    let state = through
        .lines
        .iter_mut()
        .find(|line| line.to.as_str() == "crate:shop-store")
        .expect("the line to shop-store");
    state.path = "M663 426L663 517".to_owned();
    assert!(
        problems(&through)
            .iter()
            .any(|text| text.contains("no gate"))
    );
}

#[test]
fn a_duplicate_box_or_line_gives_the_same_places_in_each_order() {
    let item = |part: &str, band: Band, removed: bool| PictureBox {
        part: stable(part),
        band,
        removed,
        outside: false,
    };
    let line = |removed: bool| PictureLine {
        from: stable("crate:a"),
        to: stable("crate:b"),
        removed,
    };
    let mut picture = crate::levels::LevelPicture {
        open: None,
        boxes: vec![
            item("crate:a", Band::Code, false),
            item("crate:b", Band::Code, true),
            item("crate:b", Band::Code, false),
        ],
        lines: vec![line(true), line(false)],
        path: Vec::new(),
        head: None,
        outside: Vec::new(),
        request: None,
        quiet: Vec::new(),
        holder: None,
        flow: None,
    };
    let first = places(&picture);
    picture.boxes.reverse();
    picture.lines.reverse();
    assert_eq!(places(&picture), first);
}
