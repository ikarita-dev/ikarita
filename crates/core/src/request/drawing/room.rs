//! The room that a drawing takes: its frames, the places that no line and no
//! word can use, and its size.

use super::super::Look;
use super::super::outside::MARGIN;
use super::super::shapes::{GRID, Rect};
use super::{Drawing, HEAD};

impl Drawing<'_> {
    pub(in crate::request) fn frames(&self) -> Vec<Rect> {
        let frames = self.layout.boxes.iter();
        frames
            .filter(|placed| placed.item.look == Look::Frame)
            .map(|placed| placed.rect)
            .chain([self.layout.frame])
            .collect()
    }

    /// The boxes, the rows and the heads: no line and no word is there.
    pub(in crate::request) fn taken(&self) -> Vec<Rect> {
        let boxes = self.layout.boxes.iter();
        boxes
            .filter(|placed| placed.item.look != Look::Frame)
            .map(|placed| placed.rect)
            .chain(self.outside.iter().map(|(_, rect)| *rect))
            .chain(self.layout.rows.iter().map(|row| row.rect))
            .chain(self.layout.quiet.iter().map(|(_, rect)| *rect))
            .chain(self.frames().iter().map(|frame| Rect {
                x: frame.x + GRID + 1,
                y: frame.y + 1,
                width: frame.width - 2 * GRID - 2,
                height: HEAD - 2,
            }))
            .collect()
    }

    pub(in crate::request) fn size(&self) -> (i32, i32) {
        let frame = self.layout.frame;
        let outside = self.outside.iter().map(|(_, rect)| *rect);
        let boxes = self.layout.boxes.iter().map(|placed| placed.rect);
        let ends = outside.chain(boxes).chain([frame]);
        let (right, bottom) = ends.fold((0, 0), |(right, bottom), rect| {
            (rect.right().max(right), rect.bottom().max(bottom))
        });
        (right + MARGIN, bottom + MARGIN)
    }
}
