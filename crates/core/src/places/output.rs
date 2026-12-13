//! The output of the places of one level (08a, "The output"): each
//! number rounded to one decimal, the size of the picture rounded up.

use super::frame::Frame;
use super::items::Level;
use super::layout::Placement;
use super::number::round_up;
use super::path::paths;
use super::routes::Shape;
use super::rows::Row;
use super::{BoxPlace, Decimal, FramePlace, LevelPlaces, LinePlace, OpenPlace};

/// The places of the level from its final places, frame and routes.
pub(super) fn output(
    level: &Level,
    rows: &[Row],
    placement: &Placement,
    frame: Option<&Frame>,
    shapes: &[Shape],
) -> LevelPlaces {
    let mut placed: Vec<(usize, usize)> = (0..level.items.len())
        .filter(|&at| !level.items[at].open)
        .filter_map(|at| placement.row_of[at].map(|row| (row, at)))
        .collect();
    placed.sort_by(|(row_a, a), (row_b, b)| {
        row_a
            .cmp(row_b)
            .then(placement.x[*a].total_cmp(&placement.x[*b]))
            .then(a.cmp(b))
    });
    let boxes = placed
        .into_iter()
        .map(|(row, at)| {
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
            }
        })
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
        })
        .collect();
    let open_part = level.open.map(|at| {
        let item = &level.items[at];
        OpenPlace {
            part: item.part.clone(),
            x: Decimal::of(placement.x[at]),
            y: Decimal::of(placement.y[at]),
            width: Decimal::of(item.width),
            height: Decimal::of(item.height),
        }
    });
    LevelPlaces {
        open: open_part.as_ref().map(|open| open.part.clone()),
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
        boxes,
        lines,
    }
}
