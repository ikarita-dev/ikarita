//! The output of the places of one level (08a, "The output"): each
//! number rounded to one decimal, the size of the picture rounded up.

use super::frame::Frame;
use super::holder::holder;
use super::items::Level;
use super::layout::Placement;
use super::number::round_up;
use super::path::{contains_path, paths};
use super::routes::Shape;
use super::rows::Row;
use super::{
    BoxPlace, Decimal, FramePlace, HeadPlace, LevelPlaces, LinePlace, OpenPlace, PathPlace,
};

/// The places of the level from its final places, frame and routes.
pub(super) fn output(
    level: &Level,
    rows: &[Row],
    placement: &Placement,
    frame: Option<&Frame>,
    shapes: &[Shape],
    contains: Option<&Shape>,
) -> LevelPlaces {
    let mut placed: Vec<(usize, usize)> = (0..level.items.len())
        .filter(|&at| !level.items[at].open && !level.items[at].path)
        .filter_map(|at| placement.row_of[at].map(|row| (row, at)))
        .collect();
    placed.sort_by(|(row_a, a), (row_b, b)| {
        row_a
            .cmp(row_b)
            .then(placement.x[*a].total_cmp(&placement.x[*b]))
            .then(a.cmp(b))
    });
    let holder = holder(level, rows, placement);
    let boxes = holder
        .into_iter()
        .chain(placed.into_iter().map(|(row, at)| {
            let item = &level.items[at];
            BoxPlace {
                part: item.part.clone(),
                band: item.band,
                removed: item.removed,
                change_only: !item.now,
                row,
                x: Decimal::of(placement.x[at]),
                y: Decimal::of(placement.y[at]),
                width: Decimal::of(item.width),
                height: Decimal::of(item.height),
                look: None,
                name: None,
                text: None,
                kind: None,
                aside: None,
            }
        }))
        .collect();
    let lines = level
        .edges
        .iter()
        .zip(paths(level, rows, placement, shapes))
        .map(|(edge, (path, arrow))| LinePlace {
            from: level.items[edge.from].part.clone(),
            to: level.items[edge.to].part.clone(),
            removed: edge.removed,
            path,
            arrow,
            word: None,
            quiet: false,
        })
        .collect();
    let open_place = level.open.map(|at| {
        let item = &level.items[at];
        OpenPlace {
            part: item.part.clone(),
            x: Decimal::of(placement.x[at]),
            y: Decimal::of(placement.y[at]),
            width: Decimal::of(item.width),
            height: Decimal::of(item.height),
        }
    });
    let open = open_place
        .as_ref()
        .map(|open| open.part.clone())
        .filter(|part| !part.as_str().is_empty());
    let (open_part, head) = match (&level.head, open_place) {
        (Some(text), Some(place)) => (
            None,
            Some(HeadPlace {
                x: place.x,
                y: place.y,
                width: place.width,
                height: place.height,
                text: text.clone(),
            }),
        ),
        (_, place) => (place, None),
    };
    let path = level
        .path
        .iter()
        .map(|(at, name, text)| PathPlace {
            name: name.clone(),
            text: text.clone(),
            x: Decimal::of(placement.x[*at]),
            y: Decimal::of(placement.y[*at]),
            width: Decimal::of(level.items[*at].width),
            height: Decimal::of(level.items[*at].height),
        })
        .collect();
    LevelPlaces {
        open,
        width: round_up(placement.width),
        height: round_up(placement.height),
        row_count: rows.len(),
        frame: frame.map(|frame| FramePlace {
            x: Decimal::of(frame.x),
            y: Decimal::of(frame.y),
            width: Decimal::of(frame.width),
            height: Decimal::of(frame.height),
            height_now: Decimal::of(frame.height_now),
        }),
        open_part,
        head,
        path,
        contains: contains.map(|shape| contains_path(level, placement, shape)),
        boxes,
        lines,
        rows: Vec::new(),
        request: None,
        groups: Vec::new(),
        flow: None,
        quiet: None,
        now: None,
    }
}
