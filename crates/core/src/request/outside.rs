//! The boxes outside the App in the picture of a request: the databases,
//! the services, the jobs and the other Apps, below the frame of the App
//! (33a, "The order").

use std::collections::BTreeMap;

use ikarita_model::StableName;

use super::shapes::{GRID, Rect, on_grid};
use crate::levels::{LevelPicture, PictureBox};
use crate::places::outside_size;

/// The space between the frame of the App and the boxes below it.
const BELOW: i32 = 72;
const GAP: i32 = 36;
const ROW_GAP: i32 = 48;
/// The room of one row below the frame, of the sides of the frame, and of
/// the path above it with the last margin.
pub(super) const ROOM: i32 = BELOW + 96;
pub(super) const SIDES: i32 = LEFT + MARGIN;
pub(super) const ABOVE: i32 = TOP + MARGIN;
/// The place of the frame: the line of the request is at its left.
pub(super) const LEFT: i32 = 96;
pub(super) const TOP: i32 = 96;
pub(super) const MARGIN: i32 = 24;

/// Places the boxes that are in no frame. `middles` are the x of the boxes
/// that each one has a line with; the nearest row goes first.
pub(super) fn place<'a>(
    picture: &LevelPicture,
    boxes: &[&'a PictureBox],
    middles: &BTreeMap<&StableName, Vec<i32>>,
    frame: &Rect,
) -> Vec<(&'a PictureBox, Rect)> {
    // A whole number: the sizes are far below the limit.
    #[allow(clippy::cast_possible_truncation)]
    let sized = |item: &PictureBox| {
        let (width, height) = outside_size(picture, item);
        (on_grid(width.ceil() as i32), height.ceil() as i32)
    };
    let mut list: Vec<(bool, i32, &PictureBox)> = boxes
        .iter()
        .map(|item| {
            let xs = middles.get(&item.part).map_or(&[][..], Vec::as_slice);
            let count = i32::try_from(xs.len()).unwrap_or(1).max(1);
            (
                item.band.is_outside(),
                xs.iter().sum::<i32>() / count,
                *item,
            )
        })
        .collect();
    list.sort_by(|a, b| (a.0, a.1, &a.2.part).cmp(&(b.0, b.1, &b.2.part)));
    let mut rows: Vec<Vec<(i32, i32, i32, &PictureBox)>> = Vec::new();
    for (small, middle, item) in list {
        let (width, height) = sized(item);
        let fits = rows.last().is_some_and(|row| {
            let used: i32 = row.iter().map(|(_, width, _, _)| width + GAP).sum();
            used + width <= frame.width && (row[0].2 > 60) != small
        });
        if !fits {
            rows.push(Vec::new());
        }
        if let Some(row) = rows.last_mut() {
            row.push((middle, width, height, item));
        }
    }
    let mut placed = Vec::new();
    let mut y = frame.bottom() + BELOW;
    for row in rows {
        let count = i32::try_from(row.len()).unwrap_or(1);
        let width: i32 = row.iter().map(|(_, width, _, _)| width + GAP).sum::<i32>() - GAP;
        let middle = row.iter().map(|(middle, ..)| middle).sum::<i32>() / count;
        // Under the boxes that use them, and never outside the frame.
        let left = (middle - width / 2).min(frame.right() - width).max(frame.x);
        let mut x = left.div_euclid(GRID) * GRID;
        let mut height = 0;
        for (_, width, tall, item) in row {
            placed.push((
                item,
                Rect {
                    x,
                    y,
                    width,
                    height: tall,
                },
            ));
            x += width + GAP;
            height = height.max(tall);
        }
        y = on_grid(y + height) + ROW_GAP;
    }
    placed
}
