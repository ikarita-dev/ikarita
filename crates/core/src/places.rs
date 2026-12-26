//! The places of one level (08a, 08b, D91, D92): the rows of the boxes and
//! the order in each row, the place of each box, the frame of the open
//! part, and the route of each line, with the text form of each number.
//!
//! The calculation uses only +, −, ×, ÷, min, max, the absolute value,
//! floor and the rounding of 08b, on 64-bit floating-point numbers, in the
//! order that the spec gives, so the same level gives the same bytes on
//! each computer (08b, "Numbers and sameness").

mod arrow;
mod aspect;
#[cfg(any(test, feature = "reference"))]
pub mod checks;
mod frame;
mod holder;
mod items;
mod layout;
mod now;
mod number;
mod of_request;
mod output;
mod path;
mod quiet;
mod routes;
mod rows;

use ikarita_model::StableName;

use crate::flow::FlowPlaces;
use crate::levels::{Band, LevelPicture};
use crate::request::Look;

pub use arrow::{Arrow, Direction};
pub(crate) use items::{outside_size, path_width};
pub use number::Decimal;
pub(crate) use of_request::path_places;
pub use of_request::{RequestPlace, RowPlace, WordPlace};
pub(crate) use quiet::{BESIDE, Block, PART_OF, QUIET_HEIGHT, QUIET_STEP, fit, quiet_width};
pub use quiet::{QuietPlace, QuietPlaces};

/// The size of a box of the band `code` or `store`, and of the box of the
/// open part (08a).
const BOX_WIDTH: f64 = 204.0;
const BOX_HEIGHT: f64 = 96.0;
/// The size of a box of the band `uses-level` or `used-by-level`.
const OUTSIDE_WIDTH: f64 = 172.0;
const OUTSIDE_HEIGHT: f64 = 54.0;
/// An outside box is at least 36 + 7.8 × n wide for a label of n
/// characters, n at most 30 (D266): the text of an outside service has
/// 17 on each side in its slanted shape, and 2 to spare.
const OUTSIDE_PAD: f64 = 36.0;
/// The kind word of an outside box on its own line: 9.5 px capitals with a
/// little letter spacing, at most 7.6 px for each character in the
/// browsers, at most 30, after the sign of a service and its gap, 20 px.
/// The chip `outside` is after the label, with its gap: 74 px (D435).
const KIND_CHAR: f64 = 7.6;
const KIND_CHARS: usize = 30;
const OUTSIDE_SIGN: f64 = 20.0;
const OUTSIDE_CHIP: f64 = 74.0;
/// The space between two boxes in one row.
const GAP_X: f64 = 34.0;
/// The space between two rows.
const GAP_Y: f64 = 54.0;
/// The space around the picture.
const MARGIN: f64 = 30.0;
/// The most boxes in one row.
const ROW_LIMIT: usize = 6;
/// The largest fit of the page (20b, D257).
const LARGEST_FIT: f64 = 1.5;
/// The passes of the order in a row.
const SWEEPS: usize = 12;
/// The space between the frame and the boxes inside it.
const FRAME_PAD: f64 = 40.0;
/// The space between the frame and the box of the open part.
const FRAME_INSET: f64 = 14.0;
/// The free space at the right of the box of the open part or the head.
const FRAME_ROOM: f64 = 80.0;
/// The head of the frame (20b): 28 high, 20 + 7.2 × n wide for a text of n
/// characters, n at most 40.
const HEAD_HEIGHT: f64 = 28.0;
const HEAD_PAD: f64 = 20.0;
const HEAD_CHAR: f64 = 7.2;
const HEAD_CHARS: usize = 40;
/// The space below the head (20b, D265): its text ends about 20 below its
/// top, so 26 more give the 34 between two boxes of a row, not the 54 of
/// a row of boxes.
const HEAD_GAP: f64 = 26.0;
/// The open folder at the top (33c, D839): the space for its name above its
/// first row, the head of its frame, and the space at its sides and below.
const HOLDER_ROOM: f64 = 24.0;
const HOLDER_HEAD: f64 = 38.0;
const HOLDER_SIDE: f64 = 20.0;
const HOLDER_BOTTOM: f64 = 16.0;
/// A box of the path row (20b): 34 high, 24 + 7.8 × n wide for a text of
/// n characters, n at most 60, and at least 72: the name of a Go module is
/// an address.
const PATH_HEIGHT: f64 = 34.0;
const PATH_PAD: f64 = 24.0;
const PATH_CHAR: f64 = 7.8;
const PATH_CHARS: usize = 30;
const PATH_MOST: usize = 60;
const PATH_LEAST: f64 = 72.0;
/// The room of the sign of a mark in the last path box of a picture with
/// an open part (20b, "The path box and the head on the page"; D260).
const PATH_SIGN: f64 = 18.0;
/// The space below the lowest box inside the frame: frame pad − 12.
const FRAME_BOTTOM: f64 = FRAME_PAD - 12.0;
/// A line crosses a frame border straight, from 8 above to 8 below it.
const GATE: f64 = 8.0;
/// The need of the row of the open part or the head, and the least width
/// of the frame: 14 + its width + 80 + 40 (338 for the box of the open
/// part).
fn open_row_need(width: f64) -> f64 {
    FRAME_INSET + width + FRAME_ROOM + FRAME_PAD
}

/// The width of a text of n characters: pad + step × min(n, most).
fn text_width(text: &str, pad: f64, step: f64, most: usize) -> f64 {
    let n = text.chars().count().min(most);
    // At most 40: exact as a floating-point number.
    #[allow(clippy::cast_precision_loss)]
    let n = n as f64;
    pad + step * n
}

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
    /// All rows, the row of the open part (or the head) and the path row
    /// included.
    pub row_count: usize,
    pub frame: Option<FramePlace>,
    /// The box of the open part of 08a, for a picture with no head.
    pub open_part: Option<OpenPlace>,
    /// The head of the frame (20b).
    pub head: Option<HeadPlace>,
    /// The boxes of the path row, from the left (20b).
    pub path: Vec<PathPlace>,
    /// The path of the grey line "contains", from the last path box to the
    /// head (20b).
    pub contains: Option<String>,
    /// In order of `row`, then `x`.
    pub boxes: Vec<BoxPlace>,
    /// In order of `from`, then `to`.
    pub lines: Vec<LinePlace>,
    /// The files and folders with no box, in the frames of a request (33a).
    pub rows: Vec<RowPlace>,
    /// The line of the request, into the way in (33a).
    pub request: Option<RequestPlace>,
    /// The shared lines of an App with no fixed folder names (33c).
    pub flow: Option<FlowPlaces>,
    /// The top folders with no part in the picture (33a, D759).
    pub quiet: Option<QuietPlaces>,
    /// The places that the structure view and the impact view draw, when
    /// they are not these (08a, "The places of now"; D271): the same
    /// picture without the boxes of the change view only and without the
    /// room of their rows. Its lines have the order of `lines`.
    pub now: Option<Box<LevelPlaces>>,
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

/// The head of the frame, with its text (20b).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadPlace {
    pub x: Decimal,
    pub y: Decimal,
    pub width: Decimal,
    pub height: Decimal,
    pub text: String,
}

/// One box of the path row: `None` for the repository (20b).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathPlace {
    pub name: Option<StableName>,
    pub text: String,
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
    /// Only in the picture of a request (33a): the size of the item, its
    /// name with a final `/` for a folder, and its facts.
    pub look: Option<Look>,
    pub name: Option<String>,
    pub text: Option<String>,
    /// Only in the picture of 33c: the kind word of a large box, and the
    /// words for whom it is there. The text then has one line for each fact.
    pub kind: Option<String>,
    pub aside: Option<String>,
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
    /// The word of the line (33a, "The words on the lines").
    pub word: Option<WordPlace>,
    /// True for a line that shows only with a selected end (33a).
    pub quiet: bool,
}

/// The places of the picture of one level (08a, 08b). The order of the
/// input does not matter.
#[must_use]
pub fn places(picture: &LevelPicture) -> LevelPlaces {
    if let Some(request) = &picture.request {
        return crate::request::places(picture, request);
    }
    if let Some(flow) = &picture.flow {
        return crate::flow::places(picture, flow);
    }
    quiet::with_block(picture, |least| parts_places(picture, least))
}

/// The places of the parts, with a frame of at least the height `least`.
fn parts_places(picture: &LevelPicture, least: f64) -> LevelPlaces {
    let mut level = items::Level::new(picture);
    level.least = least;
    // 1. The rows and the order of the boxes of now.
    let (mut rows, limit) = aspect::page_rows(&level);
    let mut placement = layout::place(&level, &rows, false);
    let now_rows: Vec<usize> = (0..rows.len())
        .filter(|&row| rows[row].kind != rows::RowKind::Path)
        .collect();
    layout::sweep(&level, &mut rows, &now_rows, false, &mut placement);
    // 2. The boxes of the change view only.
    let change_rows = rows::add_change_only(&level, &mut rows, limit);
    let mut placement = layout::place(&level, &rows, true);
    layout::sweep(&level, &mut rows, &change_rows, true, &mut placement);
    // 3. The final places, the frame and the routes.
    let mut placement = layout::place(&level, &rows, true);
    let frame = frame::frame(&level, &rows, &mut placement);
    let (routes, contains) = routes::routes(&level, &rows, &placement, frame.as_ref());
    let mut placed = output::output(
        &level,
        &rows,
        &placement,
        frame.as_ref(),
        &routes,
        contains.as_ref(),
    );
    // 4. The places of now of the structure view and the impact view.
    placed.now = now::places_of_now(&level, &rows, placement.width, &placed).map(Box::new);
    placed
}

/// The parts of the boxes of now of the band `code`, `store` or `job` of a
/// level, by row from the top, as `places` puts them (09b, "The list of
/// the parts by row"), each row in no fixed order. It computes no place
/// and no route: the page of a large level needs only its rows.
#[must_use]
pub(crate) fn code_rows(picture: &LevelPicture) -> Vec<Vec<StableName>> {
    let level = items::Level::new(picture);
    let mut rows = rows::rows_of_now(&level);
    rows::add_change_only(&level, &mut rows, ROW_LIMIT);
    rows.iter()
        .map(|row| {
            row.boxes
                .iter()
                .map(|&at| &level.items[at])
                .filter(|item| {
                    item.now
                        && !item.removed
                        && !item.open
                        && !item.path
                        && matches!(item.band, Band::Code | Band::Store | Band::Job)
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
