//! The rule of the quiet frames of the first picture of a repository (33j):
//! each one is around its rows, and on no other box.

use ikarita_model::StableName;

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

/// True when the name of a part is below the one of a frame. None for a crate
/// and for the own file of a module: their names do not say it.
pub(super) fn is_below(part: &StableName, frame: &StableName) -> Option<bool> {
    let has_path = frame.is_module() == part.is_module() && !part.is_crate();
    let between = if frame.is_module() { "::" } else { "/" };
    has_path.then(|| part.key().starts_with(&format!("{}{between}", frame.key())))
}
