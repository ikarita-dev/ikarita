//! The frame and the box of the open part (08a, "The frame and the box of
//! the open part").

use super::items::Level;
use super::layout::{Placement, holder_more};
use super::rows::Row;
use super::{FRAME_BOTTOM, FRAME_INSET, FRAME_PAD, GAP_X, open_row_need};

/// The frame of the open part, in full values.
#[derive(Clone, Copy, Debug)]
pub(super) struct Frame {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub height_now: f64,
}

impl Frame {
    /// The limits of a row inside the frame: a line that crosses it stays
    /// inside the frame, away from its sides (08a).
    pub(super) fn limits(&self) -> (f64, f64) {
        let half_gap = GAP_X / 2.0;
        (
            self.x + FRAME_PAD - half_gap,
            self.x + self.width - FRAME_PAD + half_gap,
        )
    }

    /// The borders across the picture, from the top: the top (true), the
    /// bottom of now and, when the two heights are different, the bottom.
    pub(super) fn borders(&self) -> Vec<(f64, bool)> {
        let mut borders = vec![(self.y, true), (self.y + self.height_now, false)];
        if self.height != self.height_now {
            borders.push((self.y + self.height, false));
        }
        borders
    }
}

/// The frame of the level, with the final places; it moves the box of the
/// open part or the head to the top left of the frame. `None` for a
/// picture with neither (level 1 of 08a).
pub(super) fn frame(level: &Level, rows: &[Row], placement: &mut Placement) -> Option<Frame> {
    let open = level.open?;
    let more = holder_more(level, rows);
    let open_bottom = placement.y[open] + level.items[open].height;
    let bounds = |now_only: bool| -> Option<(f64, f64, f64)> {
        let mut bounds: Option<(f64, f64, f64)> = None;
        for (at, item) in level.items.iter().enumerate() {
            let inside = !item.open
                && !item.path
                && !item.band.is_outside()
                && placement.row_of[at].is_some();
            if !inside || (now_only && !item.now) {
                continue;
            }
            let (left, right) = (placement.x[at], placement.x[at] + item.width);
            let bottom = placement.y[at] + item.height;
            bounds = Some(match bounds {
                None => (left, right, bottom),
                Some((x0, x1, b)) => (x0.min(left), x1.max(right), b.max(bottom)),
            });
        }
        bounds
    };
    let (x0, x1, bottom) = match bounds(false) {
        Some((left, right, bottom)) => (
            left - FRAME_PAD - more,
            right + FRAME_PAD,
            bottom + FRAME_BOTTOM,
        ),
        None => (0.0, 0.0, open_bottom + FRAME_PAD),
    };
    let bottom_now = match bounds(true) {
        Some((_, _, bottom)) => bottom + FRAME_BOTTOM,
        None => open_bottom + FRAME_PAD,
    };
    let width = (x1 - x0).max(open_row_need(level.items[open].width));
    let x = (placement.width - width - more) / 2.0;
    placement.x[open] = x + FRAME_INSET;
    let y = placement.y[open] - FRAME_INSET;
    Some(Frame {
        x,
        y,
        width,
        height: (bottom - y).max(level.least),
        // With a removed row below the frame of now, the places of now have
        // the least height by themselves.
        height_now: if bottom > bottom_now {
            bottom_now - y
        } else {
            (bottom_now - y).max(level.least)
        },
    })
}
