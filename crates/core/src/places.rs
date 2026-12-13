//! The places of one level (08a, 08b, D91, D92): the rows of the boxes and
//! the order in each row, the place of each box, the frame of the open
//! part, and the route of each line, with the text form of each number.
//!
//! The calculation uses only +, −, ×, ÷, min, max, the absolute value,
//! floor and the rounding of 08b, on 64-bit floating-point numbers, in the
//! order that the spec gives, so the same level gives the same bytes on
//! each computer (08b, "Numbers and sameness").

#[cfg(any(test, feature = "reference"))]
pub mod checks;
mod frame;
mod items;
mod layout;
mod number;
mod output;
mod path;
mod routes;
mod rows;

use ikarita_model::StableName;

use crate::levels::{Band, LevelPicture};

pub use number::Decimal;

/// The size of a box of the band `code` or `store`, and of the box of the
/// open part (08a).
const BOX_WIDTH: f64 = 204.0;
const BOX_HEIGHT: f64 = 96.0;
/// The size of a box of the band `uses-level` or `used-by-level`.
const OUTSIDE_WIDTH: f64 = 172.0;
const OUTSIDE_HEIGHT: f64 = 54.0;
/// The space between two boxes in one row.
const GAP_X: f64 = 34.0;
/// The space between two rows.
const GAP_Y: f64 = 54.0;
/// The space around the picture.
const MARGIN: f64 = 30.0;
/// The most boxes in one row.
const ROW_LIMIT: usize = 6;
/// The passes of the order in a row.
const SWEEPS: usize = 12;
/// The space between the frame and the boxes inside it.
const FRAME_PAD: f64 = 40.0;
/// The space between the frame and the box of the open part.
const FRAME_INSET: f64 = 14.0;
/// The free space at the right of the box of the open part.
const FRAME_ROOM: f64 = 80.0;
/// The space below the lowest box inside the frame: frame pad − 12.
const FRAME_BOTTOM: f64 = FRAME_PAD - 12.0;
/// A line crosses a frame border straight, from 8 above to 8 below it.
const GATE: f64 = 8.0;
/// The need of the row of the open part, and the least width of the
/// frame: 14 + 204 + 80 + 40 = 338.
const OPEN_ROW_NEED: f64 = FRAME_INSET + BOX_WIDTH + FRAME_ROOM + FRAME_PAD;

/// The extra space for n lines that cross a frame border:
/// min(40, 2 × max(0, n − 8)) (08a).
fn growth(lines: usize) -> f64 {
    let over = lines.saturating_sub(8).min(20);
    // At most 20: exact as a floating-point number.
    #[allow(clippy::cast_precision_loss)]
    let over = over as f64;
    (2.0 * over).min(40.0)
}

/// The places of one level: the data that the page draws and that a
/// snapshot holds (08a, "The output").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelPlaces {
    pub open: Option<StableName>,
    /// The width of the picture, rounded up.
    pub width: u64,
    /// The height of the picture, rounded up.
    pub height: u64,
    /// All rows, the row of the open part included.
    pub row_count: usize,
    pub frame: Option<FramePlace>,
    pub open_part: Option<OpenPlace>,
    /// In order of `row`, then `x`.
    pub boxes: Vec<BoxPlace>,
    /// In order of `from`, then `to`.
    pub lines: Vec<LinePlace>,
}

/// The frame of the open part, with its height and its height of now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FramePlace {
    pub x: Decimal,
    pub y: Decimal,
    pub width: Decimal,
    pub height: Decimal,
    pub height_now: Decimal,
}

/// The box of the open part, at the top left of the frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenPlace {
    pub part: StableName,
    pub x: Decimal,
    pub y: Decimal,
    pub width: Decimal,
    pub height: Decimal,
}

/// The place of one box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoxPlace {
    pub part: StableName,
    pub band: Band,
    pub removed: bool,
    /// True for a box of the change view only (08a).
    pub change_only: bool,
    /// The row, from 0 at the top, over all rows.
    pub row: usize,
    pub x: Decimal,
    pub y: Decimal,
    pub width: Decimal,
    pub height: Decimal,
}

/// The route of one line: its path in the text form of 08b, and its
/// arrow at the used part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinePlace {
    pub from: StableName,
    pub to: StableName,
    pub removed: bool,
    pub path: String,
    pub arrow: Arrow,
}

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
}

impl Direction {
    /// The machine value: `down`, `up` or `right`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Direction::Down => "down",
            Direction::Up => "up",
            Direction::Right => "right",
        }
    }
}

/// The places of the picture of one level (08a, 08b). The order of the
/// input does not matter.
#[must_use]
pub fn places(picture: &LevelPicture) -> LevelPlaces {
    let level = items::Level::new(picture);
    // 1. The rows and the order of the boxes of now.
    let mut rows = rows::rows_of_now(&level);
    let mut placement = layout::place(&level, &rows, false);
    let now_rows: Vec<usize> = (0..rows.len()).collect();
    layout::sweep(&level, &mut rows, &now_rows, false, &mut placement);
    // 2. The boxes of the change view only.
    let change_rows = rows::add_change_only(&level, &mut rows);
    let mut placement = layout::place(&level, &rows, true);
    layout::sweep(&level, &mut rows, &change_rows, true, &mut placement);
    // 3. The final places, the frame and the routes.
    let mut placement = layout::place(&level, &rows, true);
    let frame = frame::frame(&level, &mut placement);
    let routes = routes::routes(&level, &rows, &placement, frame.as_ref());
    output::output(&level, &rows, &placement, frame.as_ref(), &routes)
}

/// The parts of the boxes of now of the band `code` or `store` of a
/// level, by row from the top, as `places` puts them (09b, "The list of
/// the parts by row"), each row in no fixed order. It computes no place
/// and no route: the page of a large level needs only its rows.
#[must_use]
pub(crate) fn code_rows(picture: &LevelPicture) -> Vec<Vec<StableName>> {
    let level = items::Level::new(picture);
    let mut rows = rows::rows_of_now(&level);
    rows::add_change_only(&level, &mut rows);
    rows.iter()
        .map(|row| {
            row.boxes
                .iter()
                .map(|&at| &level.items[at])
                .filter(|item| {
                    item.now
                        && !item.removed
                        && !item.open
                        && matches!(item.band, Band::Code | Band::Store)
                })
                .map(|item| item.part.clone())
                .collect::<Vec<_>>()
        })
        .filter(|row| !row.is_empty())
        .collect()
}

/// The rank of each code part of now of a level (08a, "The rank of a
/// code part"), in no fixed order: the limit of a picture of the
/// committed map counts the parts of each rank (09b).
pub(crate) fn ranks(picture: &LevelPicture) -> Vec<usize> {
    let level = items::Level::new(picture);
    (0..level.items.len())
        .filter(|&at| level.is_code_of_now(at))
        .map(|at| level.items[at].rank)
        .collect()
}

#[cfg(test)]
mod tests;
