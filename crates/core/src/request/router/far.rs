//! The least cost that a route still has to its box (33b): with it, the search
//! looks near that box first.

use super::{BORDER, Router, STEP};
use crate::request::shapes::{GRID, Rect};

pub(super) struct Far {
    /// The second box, when the search uses the cost.
    to: Option<Rect>,
    columns: usize,
    /// The frames around the second box and not around the first one.
    into: Vec<Rect>,
    /// The frames around the first box and not around the second one.
    out_of: Vec<Rect>,
}

impl Far {
    pub(super) fn new(router: &Router, from: &Rect, to: &Rect) -> Self {
        let holds = |frame: &Rect, own: &Rect| {
            frame != own && frame.has(own.x, own.y) && frame.has(own.right(), own.bottom())
        };
        let between = |a: &Rect, b: &Rect| -> Vec<Rect> {
            let all = router.frames.iter().filter(|_| router.direct);
            all.filter(|frame| holds(frame, a) && !frame.has(b.x, b.y))
                .copied()
                .collect()
        };
        Far {
            to: router.direct.then_some(*to),
            columns: usize::try_from(router.columns).unwrap_or(1),
            into: between(to, from),
            out_of: between(from, to),
        }
    }

    /// The least cost from a point of the grid to the second box.
    pub(super) fn least(&self, at: usize) -> u32 {
        let Some(to) = &self.to else { return 0 };
        let x = i32::try_from(at % self.columns).unwrap_or(0) * GRID;
        let y = i32::try_from(at / self.columns).unwrap_or(0) * GRID;
        let away = |value: i32, low: i32, high: i32| (low - value).max(value - high).max(0);
        let far = away(x, to.x, to.right()) + away(y, to.y, to.bottom());
        // Each frame between the two boxes has its border.
        let is_in =
            |frame: &&Rect| x > frame.x && x < frame.right() && y > frame.y && y < frame.bottom();
        let borders = self.into.iter().filter(|frame| !frame.has(x, y)).count()
            + self.out_of.iter().filter(is_in).count();
        far.unsigned_abs() / GRID.unsigned_abs() * STEP
            + u32::try_from(borders).unwrap_or(0) * BORDER
    }
}
