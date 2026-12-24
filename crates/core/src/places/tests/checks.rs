//! The checks of the routes (08b, "Tests", check 3) against the three
//! wrong routes that the verification of the audit of M2 found: each one
//! passed the checks before.

use super::super::checks::problems;
use super::super::{Direction, LevelPlaces, number::Decimal, places};
use crate::levels::{Band, LevelPicture, PictureBox, PictureLine};
use crate::tests::maps::stable;

/// Four crates: a uses b, b uses c, a uses c, c uses d.
fn four() -> LevelPlaces {
    let picture = LevelPicture {
        open: None,
        boxes: ["crate:a", "crate:b", "crate:c", "crate:d"]
            .iter()
            .map(|part| PictureBox {
                part: stable(part),
                band: Band::Code,
                removed: false,
                outside: false,
            })
            .collect(),
        lines: [
            ("crate:a", "crate:b"),
            ("crate:b", "crate:c"),
            ("crate:a", "crate:c"),
            ("crate:c", "crate:d"),
        ]
        .iter()
        .map(|(from, to)| PictureLine {
            from: stable(from),
            to: stable(to),
            removed: false,
        })
        .collect(),
        path: Vec::new(),
        head: None,
        outside: Vec::new(),
        request: None,
        quiet: Vec::new(),
        holder: None,
        flow: None,
    };
    let placed = places(&picture);
    assert_eq!(problems(&placed), Vec::<String>::new());
    placed
}

fn line_index(placed: &LevelPlaces, from: &str, to: &str) -> usize {
    placed
        .lines
        .iter()
        .position(|line| line.from.as_str() == from && line.to.as_str() == to)
        .unwrap_or_else(|| panic!("no line {from} -> {to}"))
}

fn has(placed: &LevelPlaces, words: &str) -> bool {
    problems(placed).iter().any(|text| text.contains(words))
}

/// The places of the probe (the boxes of the four crates) are the places
/// that the counter-examples use.
#[test]
fn the_counter_examples_use_the_places_of_the_probe() {
    let placed = four();
    let rect = |part: &str| {
        let item = placed
            .boxes
            .iter()
            .find(|item| item.part.as_str() == part)
            .expect("a box");
        [item.x, item.y, item.width, item.height].map(|value| value.to_string())
    };
    assert_eq!(rect("crate:d")[1], "330");
    assert_eq!(rect("crate:d")[3], "96");
}

/// Counter-example 1: a Down line that starts on the top of its `from`
/// box and goes down through that box.
#[test]
fn a_route_through_its_own_end_box_is_found() {
    let mut placed = four();
    let at = line_index(&placed, "crate:a", "crate:b");
    let line = &mut placed.lines[at];
    line.path = "M338 30L338 136L338 136L338 173".to_owned();
    (line.arrow.x, line.arrow.y) = (Decimal::of(338.0), Decimal::of(180.0));
    line.arrow.direction = Direction::Down;
    assert!(
        has(&placed, "goes through the box crate:a"),
        "{:?}",
        problems(&placed)
    );
}

/// Counter-example 2: a long segment that 24 samples step over; it
/// crosses box `d` two times.
#[test]
fn a_box_between_two_samples_is_found() {
    let mut placed = four();
    let at = line_index(&placed, "crate:a", "crate:c");
    placed.lines[at].path = "M212.2 126L370 126L370 4926L370 300L93.2 300L93.2 323".to_owned();
    assert!(
        has(&placed, "goes through the box crate:d"),
        "{:?}",
        problems(&placed)
    );
}

/// Counter-example 3: a Right line whose start and arrow are far above
/// both boxes.
#[test]
fn a_right_line_off_its_boxes_in_y_is_found() {
    let mut placed = four();
    let at = placed
        .lines
        .iter()
        .position(|line| line.arrow.direction == Direction::Right)
        .expect("a line to the next box");
    placed.lines[at].path = "M234 -500L261 -500".to_owned();
    placed.lines[at].arrow.y = Decimal::of(-500.0);
    assert!(
        has(&placed, "does not start and end"),
        "{:?}",
        problems(&placed)
    );
}
