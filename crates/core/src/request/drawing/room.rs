//! The room that a drawing takes: its frames, the places that no line and no
//! word can use, and its size.

use super::super::Look;
use super::super::inside::size_of;
use super::super::outside::MARGIN;
use super::super::shapes::{GRID, Rect};
use super::{Drawing, HEAD};

impl Drawing<'_> {
    pub(in crate::request) fn frames(&self) -> Vec<Rect> {
        let frames = self.layout.boxes.iter();
        frames
            .filter(|placed| placed.item.look == Look::Frame)
            .map(|placed| placed.rect)
            .chain(self.layout.groups.iter().map(|group| group.rect))
            .chain((self.request.repository.is_none()).then_some(self.layout.frame))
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

    /// How large the drawing is on a screen, in thousandths.
    pub(in crate::request) fn zoom(&self) -> i32 {
        let (width, height) = self.size();
        size_of(width, height)
    }

    pub(in crate::request) fn size(&self) -> (i32, i32) {
        let frame = self.layout.frame;
        let outside = self.outside.iter().map(|(_, rect)| *rect);
        let boxes = self.layout.boxes.iter().map(|placed| placed.rect);
        // A line to a store beside the boxes passes below them (33i).
        let low = self.outside.iter().map(|(_, rect)| rect.bottom()).max();
        let last = boxes.clone().map(|rect| rect.bottom()).max();
        let is_beside = self.request.inside.is_some() && low.is_some() && low < last;
        let quiet = self.layout.quiet.iter().map(|(_, rect)| *rect);
        let quiet = quiet.filter(|_| self.request.repository.is_some());
        let groups = self.layout.groups.iter().map(|group| group.rect);
        let ends = outside
            .chain(groups)
            .chain(quiet)
            .chain(boxes)
            .chain([frame]);
        let (right, bottom) = ends.fold((0, 0), |(right, bottom), rect| {
            (rect.right().max(right), rect.bottom().max(bottom))
        });
        // A line at the right of the last box, with its words (33j).
        let is_free = self.request.repository.is_some() && self.layout.quiet.is_empty();
        let own = self.request.repository.as_ref();
        let has_words = own.is_some_and(|own| own.services.is_some());
        let lane = if has_words { 4 } else { 2 };
        let right = right + if is_free { lane * MARGIN } else { 0 };
        let below = if is_beside { 2 * MARGIN } else { MARGIN };
        (right + MARGIN, bottom + below)
    }
}
