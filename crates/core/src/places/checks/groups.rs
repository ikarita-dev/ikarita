//! The rule of the quiet frames of the first picture of a repository (33j):
//! each one is around its rows, and on no other box.

use super::super::{GroupPlace, LevelPlaces};
use super::Rect;
use super::request::inside;

pub(super) fn problems(placed: &LevelPlaces) -> Vec<String> {
    let mut problems = Vec::new();
    for group in &placed.groups {
        let frame = rect(group);
        for item in &placed.boxes {
            let own = Rect::of(item);
            if own.overlaps(frame) && !inside(own, frame) && !inside(frame, own) {
                problems.push(format!("the box {} is on {}", item.part, group.text));
            }
        }
    }
    problems
}

pub(super) fn rect(group: &GroupPlace) -> Rect {
    Rect {
        x: group.x.value(),
        y: group.y.value(),
        width: group.width.value(),
        height: group.height.value(),
    }
}
