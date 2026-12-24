//! The shapes of the picture of a request in whole numbers: a grid of 12
//! points, so that the same map gives the same picture on each computer.

/// The step of the grid: the distance of two lines beside each other.
pub(super) const GRID: i32 = 12;

/// A rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub(crate) fn right(&self) -> i32 {
        self.x + self.width
    }

    pub(crate) fn bottom(&self) -> i32 {
        self.y + self.height
    }

    /// True for a point in the rectangle or on its border.
    pub(crate) fn has(&self, x: i32, y: i32) -> bool {
        x >= self.x && x <= self.right() && y >= self.y && y <= self.bottom()
    }

    /// True when the two have a common area.
    pub(crate) fn meets(&self, other: &Rect) -> bool {
        self.x < other.right()
            && other.x < self.right()
            && self.y < other.bottom()
            && other.y < self.bottom()
    }

    /// True when a straight line between two points of the grid passes
    /// through the rectangle, not only along its border.
    pub(crate) fn is_crossed(&self, a: (i32, i32), b: (i32, i32)) -> bool {
        let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
        let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
        x0 < self.right() && x1 > self.x && y0 < self.bottom() && y1 > self.y
    }
}

/// The next number of the grid at or above a number.
pub(crate) fn on_grid(value: i32) -> i32 {
    value.div_euclid(GRID) * GRID + if value.rem_euclid(GRID) == 0 { 0 } else { GRID }
}

/// The width of a text: tenths of a point for each character.
pub(crate) fn text_width(text: &str, tenths: i32) -> i32 {
    let count = i32::try_from(text.chars().filter(|c| *c != '`').count()).unwrap_or(i32::MAX / 100);
    (count.min(200) * tenths + 9) / 10
}
