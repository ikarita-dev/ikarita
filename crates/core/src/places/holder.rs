//! The open folder at the top of a picture (33c, D839): `src/` of a crate is
//! there one time, as a frame around its parts.

use super::items::Level;
use super::layout::{Placement, held_rows, holder_more, row_height};
use super::rows::Row;
use super::{BoxPlace, Decimal, GAP_X, HOLDER_BOTTOM, HOLDER_HEAD, HOLDER_SIDE};
use crate::levels::{Band, folder_name};
use crate::request::Look;

/// The frame of the folder, when it holds a part of the picture.
pub(super) fn holder(level: &Level, rows: &[Row], placement: &Placement) -> Option<BoxPlace> {
    let (path, name) = level.holder.as_ref()?;
    let held = held_rows(level, rows);
    let (first, last) = (*held.first()?, *held.last()?);
    let boxes = || held.iter().flat_map(|&row| &rows[row].boxes);
    let left =
        boxes().map(|&at| placement.x[at]).fold(f64::MAX, f64::min) - holder_more(level, rows);
    let right = boxes()
        .map(|&at| placement.x[at] + level.items[at].width)
        .fold(f64::MIN, f64::max);
    let top = placement.row_y[first] - HOLDER_HEAD;
    let bottom = placement.row_y[last] + row_height(level, &rows[last]) + HOLDER_BOTTOM;
    Some(BoxPlace {
        part: folder_name(path),
        band: Band::Code,
        removed: false,
        change_only: false,
        row: first,
        x: Decimal::of(left - HOLDER_SIDE),
        y: Decimal::of(top),
        width: Decimal::of(right - left + 2.0 * HOLDER_SIDE),
        height: Decimal::of(bottom - top),
        look: Some(Look::Frame),
        name: Some(name.clone()),
        text: None,
        kind: None,
        aside: None,
    })
}

/// The x of a pass beside the frame of an open folder: the ideal x when it
/// is free, else the nearest side.
pub(super) fn around(folder: &BoxPlace, ideal: f64) -> (f64, Option<usize>) {
    let left = folder.x.value() - GAP_X / 2.0;
    let right = folder.x.value() + folder.width.value() + GAP_X / 2.0;
    if ideal < left || ideal > right {
        (ideal, None)
    } else if ideal - left <= right - ideal {
        (left, Some(0))
    } else {
        (right, Some(1))
    }
}
