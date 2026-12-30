//! The two columns of the helpers (33c): the most used one is at the left,
//! the next one at its right.

use super::layout::{Layout, MARGIN, width};
use super::{Column, FlowBox, FlowPicture};
use crate::levels::LevelPicture;
use crate::request::Rect;

/// The lane between the two columns: room for an arrow.
const LANE: i32 = 24;
/// The room for a picture in a window of 1440 × 900, beside the list.
const WINDOW: (i32, i32) = (1168, 810);

/// The size of a complete picture in this window, in tenths of a percent.
fn fits((width, height): (i32, i32)) -> i32 {
    (WINDOW.0 * 1000 / width).min(WINDOW.1 * 1000 / height)
}

impl<'a> Layout<'a> {
    /// With two columns of helpers when they make the picture larger.
    pub(super) fn new(picture: &'a LevelPicture, flow: &'a FlowPicture, all: bool) -> Self {
        let one = Self::with(picture, flow, all, false);
        if fits(one.size()) >= 1000 {
            return one;
        }
        let two = Self::with(picture, flow, all, true);
        if fits(two.size()) > fits(one.size()) {
            two
        } else {
            one
        }
    }

    pub(super) fn size(&self) -> (i32, i32) {
        let low = self.outside.iter().map(|(_, rect, _)| rect.bottom()).max();
        let wide = self.outside.iter().map(|(_, rect, _)| rect.right()).max();
        (
            wide.unwrap_or(0).max(self.frame.right()) + MARGIN,
            low.unwrap_or(0).max(self.frame.bottom()) + MARGIN,
        )
    }
}

/// One column of boxes, and the place of its first helper with another one
/// beside it.
pub(super) struct Pairs {
    first: usize,
    left: i32,
    pub width: i32,
}

impl Pairs {
    /// Each column of helpers has the width of its own texts, and the large
    /// boxes above have the width of both.
    pub(super) fn new(items: &[&FlowBox], least: i32, is_wanted: bool) -> Self {
        let is_helper = |item: &&FlowBox| item.column == Column::Helper;
        let first = items.iter().position(is_helper).unwrap_or(items.len());
        if !is_wanted || items.len() < first + 2 {
            let (first, width) = (items.len(), width(items, least));
            return Pairs {
                first,
                left: width,
                width,
            };
        }
        let own = |side: usize| -> i32 {
            let own: Vec<&FlowBox> = items[first + side..].iter().step_by(2).copied().collect();
            width(&own, 84)
        };
        let (left, right) = (own(0), own(1));
        let width = width(&items[..first], least).max(left + LANE + right);
        let left = left + (width - left - LANE - right) / 2;
        Pairs { first, left, width }
    }

    pub(super) fn is_right(&self, at: usize) -> bool {
        at > self.first && (at - self.first) % 2 == 1
    }

    pub(super) fn rect(&self, at: usize, x: i32, y: i32, height: i32) -> Rect {
        let (x, width) = if self.is_right(at) {
            (x + self.left + LANE, self.width - self.left - LANE)
        } else if at >= self.first {
            (x, self.left)
        } else {
            (x, self.width)
        };
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    /// The x of the lane at the right side of a helper at the left.
    pub(super) fn beside(&self, at: usize, x: i32) -> Option<i32> {
        (at >= self.first && !self.is_right(at)).then_some(x + self.left + LANE / 2 + 2)
    }
}
