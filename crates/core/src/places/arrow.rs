//! The arrow head of a line (08a).

use super::Decimal;

/// The point and the direction of the arrow head of a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arrow {
    pub x: Decimal,
    pub y: Decimal,
    pub direction: Direction,
}

/// The direction of an arrow head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Down,
    Up,
    Right,
    Left,
}

impl Direction {
    /// The machine value: `down`, `up`, `right` or `left`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Direction::Down => "down",
            Direction::Up => "up",
            Direction::Right => "right",
            Direction::Left => "left",
        }
    }
}
