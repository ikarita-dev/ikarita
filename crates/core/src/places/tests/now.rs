//! The places of now (08a, "The places of now"; D271): the structure view
//! and the impact view draw a picture with no room for the boxes of the
//! change view only.

use super::super::checks::problems;
use super::super::{LevelPlaces, places};
use crate::levels::{Band, LevelPicture, PathBox, PictureBox, PictureLine};
use crate::tests::maps::stable;

/// The folder `crates/` of `example-shop` as its picture shows it: six
/// crates in two rows, the database and the bucket under the frame, and,
/// with `removed`, the removed crate `shop-legacy-export` that uses
/// `shop-store`.
fn crates(removed: bool) -> LevelPicture {
    let code = [
        "crate:shop-admin",
        "crate:shop-api",
        "crate:shop-cli",
        "crate:shop-core",
        "crate:shop-notify",
        "crate:shop-store",
    ];
    let mut boxes: Vec<PictureBox> = code
        .iter()
        .map(|part| PictureBox {
            part: stable(part),
            band: Band::Code,
            removed: false,
            outside: false,
        })
        .collect();
    for part in ["d1:shop-production", "r2:shop-files"] {
        boxes.push(PictureBox {
            part: stable(part),
            band: Band::UsedByLevel,
            removed: false,
            outside: false,
        });
    }
    let mut pairs = vec![
        ("crate:shop-admin", "crate:shop-core", false),
        ("crate:shop-admin", "crate:shop-store", false),
        ("crate:shop-api", "crate:shop-core", false),
        ("crate:shop-api", "crate:shop-notify", false),
        ("crate:shop-api", "crate:shop-store", false),
        ("crate:shop-api", "r2:shop-files", false),
        ("crate:shop-cli", "crate:shop-core", false),
        ("crate:shop-cli", "crate:shop-store", false),
        ("crate:shop-notify", "crate:shop-core", false),
        ("crate:shop-store", "crate:shop-core", false),
        ("crate:shop-store", "d1:shop-production", false),
        ("crate:shop-store", "r2:shop-files", false),
    ];
    if removed {
        boxes.push(PictureBox {
            part: stable("crate:shop-legacy-export"),
            band: Band::Code,
            removed: true,
            outside: false,
        });
        pairs.push(("crate:shop-legacy-export", "crate:shop-store", true));
    }
    LevelPicture {
        open: Some(stable("dir:crates")),
        boxes,
        lines: pairs
            .iter()
            .map(|&(from, to, removed)| PictureLine {
                from: stable(from),
                to: stable(to),
                removed,
            })
            .collect(),
        path: vec![
            PathBox {
                name: None,
                text: "shop".to_owned(),
            },
            PathBox {
                name: Some(stable("dir:crates")),
                text: "crates/".to_owned(),
            },
        ],
        head: Some("crates/ · 6 inside".to_owned()),
        outside: vec![
            (
                stable("d1:shop-production"),
                "shop-production".to_owned(),
                "D1 database".to_owned(),
            ),
            (
                stable("r2:shop-files"),
                "shop-files".to_owned(),
                "R2 bucket".to_owned(),
            ),
        ],
        request: None,
        quiet: Vec::new(),
        holder: None,
        flow: None,
    }
}

/// The places of now as the structure view draws them: without the
/// removed lines, which keep their routes of the change view.
pub(super) fn drawn(now: &LevelPlaces) -> LevelPlaces {
    let mut drawn = now.clone();
    drawn.lines.retain(|line| !line.removed);
    drawn
}

/// Each box as "part x y", in the order of the places.
fn boxes(placed: &LevelPlaces) -> Vec<String> {
    placed
        .boxes
        .iter()
        .filter(|item| !item.change_only)
        .map(|item| format!("{} {} {}", item.part, item.x, item.y))
        .collect()
}

/// Each line of now as "from to path".
fn lines(placed: &LevelPlaces) -> Vec<String> {
    placed
        .lines
        .iter()
        .filter(|line| !line.removed)
        .map(|line| format!("{} {} {}", line.from, line.to, line.path))
        .collect()
}

#[test]
fn the_structure_view_has_no_room_for_a_removed_row_above_the_outside_row() {
    let placed = places(&crates(true));
    let now = placed.now.as_deref().expect("the places of now");
    let frame = now.frame.expect("a frame");
    let bottom = frame.y.value() + frame.height.value();
    assert_eq!(frame.height, frame.height_now);
    let below = now
        .boxes
        .iter()
        .filter(|item| item.band == Band::UsedByLevel)
        .map(|item| item.y.value())
        .fold(f64::INFINITY, f64::min);
    let path = &now.path[0];
    let above = frame.y.value() - (path.y.value() + path.height.value());
    // The gap under the frame is the gap between the path row and the
    // frame, not that gap plus the removed row.
    assert!(
        (below - bottom - above).abs() < 0.11,
        "the gap under the frame is {}, the gap above it is {above}",
        below - bottom
    );
    // The change view keeps the room of the removed row.
    let all = placed.frame.expect("a frame");
    let removed = placed
        .boxes
        .iter()
        .find(|item| item.removed)
        .expect("the removed box");
    assert!(removed.y.value() > all.y.value() + all.height_now.value());
    let outside = placed
        .boxes
        .iter()
        .find(|item| item.band == Band::UsedByLevel)
        .expect("an outside box");
    assert!(outside.y.value() > removed.y.value() + removed.height.value());
    assert!(below < outside.y.value());
}

#[test]
fn the_places_of_now_are_the_places_of_the_picture_without_its_removed_parts() {
    let with = places(&crates(true));
    let without = places(&crates(false));
    assert!(without.now.is_none());
    let now = with.now.as_deref().expect("the places of now");
    assert_eq!(boxes(now), boxes(&without));
    assert_eq!(lines(now), lines(&without));
    assert_eq!(now.frame, without.frame);
    assert_eq!(now.head, without.head);
    assert_eq!(now.contains, without.contains);
    assert_eq!(now.height, without.height);
    // The boxes of now keep their x in the three views (D38).
    let x = |placed: &LevelPlaces| -> Vec<String> {
        placed
            .boxes
            .iter()
            .filter(|item| !item.change_only)
            .map(|item| format!("{} {}", item.part, item.x))
            .collect()
    };
    assert_eq!(x(now), x(&with));
    assert_eq!(problems(&drawn(now)), Vec::<String>::new());
}

#[test]
fn the_lines_of_now_have_the_order_of_the_lines_of_the_change_view() {
    let placed = places(&crates(true));
    let now = placed.now.as_deref().expect("the places of now");
    let pairs = |placed: &LevelPlaces| -> Vec<String> {
        placed
            .lines
            .iter()
            .map(|line| format!("{} {} {}", line.from, line.to, line.removed))
            .collect()
    };
    assert_eq!(pairs(now), pairs(&placed));
    assert!(now.now.is_none());
}

#[test]
fn a_picture_with_only_boxes_of_now_has_no_places_of_now() {
    assert!(places(&crates(false)).now.is_none());
}
