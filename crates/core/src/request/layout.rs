//! The places of the frames and the boxes of an App (33b, "The core"): the
//! columns from the way in to the pages, the rows of each column, and what
//! is inside each frame.

use ikarita_model::{StableName, Station};

use super::shapes::{GRID, Rect, on_grid, text_width};
use super::{Item, Look, More};
use crate::tree::TopFolder;

mod quiet;
mod sizes;

pub(super) use sizes::has_two_columns;
pub(super) use sizes::len;
use sizes::{beside, is_way, lane, lanes, need, rows, split};

/// A large box: the kind word, the name, the facts and the button.
pub(super) const LARGE_HEIGHT: i32 = 96;
const LARGE_WIDTH: i32 = 228;
/// A small box, on a step of three lines of the grid: its middle is on one.
const SMALL_HEIGHT: i32 = 30;
const SMALL_STEP: i32 = 36;
/// The space more between two rows with a line between them.
const LINE_GAP: i32 = 24;
/// A file with no box of its own.
const ROW_STEP: i32 = 24;
/// The head of a frame, and the space inside its other sides.
pub(super) const HEAD: i32 = 48;
const PAD: i32 = 24;
/// The space between two columns: a line with its word passes there.
const COLUMN_GAP: i32 = 60;
/// The same beside a folder that is its own routes: `requests` comes back.
const WIDE_GAP: i32 = 120;
/// The same between the two columns inside a frame.
const INNER_GAP: i32 = 72;
/// The space between two large items of a column.
const GAP: i32 = 48;
/// The lanes beside the small boxes between two stations: the lines from
/// one to the other, with their words, are at the left.
const LANE_LEFT: i32 = 72;
const LANE_RIGHT: i32 = 24;
/// The lanes inside the frame of the App, right of its columns and below.
const APP_RIGHT: i32 = 36;
const APP_BOTTOM: i32 = 48;
/// The tenths of a point of one character of a name, of a line of facts,
/// and of a row.
const NAME: i32 = 84;
pub(super) const TEXT: i32 = 66;
const ROW: i32 = 72;
/// The most characters of a name that count: a longer one ends with `…`.
const NAME_CHARS: i32 = 26;

/// One box with its place.
#[derive(Clone, Copy, Debug)]
pub(super) struct Placed<'a> {
    pub item: &'a Item,
    pub rect: Rect,
}

/// One row of a frame: a file or a folder, or `+N more`.
#[derive(Clone, Debug)]
pub(super) struct PlacedRow<'a> {
    pub holder: &'a StableName,
    pub name: String,
    pub note: Option<&'a str>,
    pub more: bool,
    pub rect: Rect,
}

/// A quiet frame around some rows that are no folder (33j): a joined line ends
/// at it.
#[derive(Clone, Debug)]
pub(super) struct Group {
    /// The end of the lines to it.
    pub end: StableName,
    pub text: String,
    pub rect: Rect,
}

/// The boxes, the rows and the frame of one App.
#[derive(Debug, Default)]
pub(super) struct Layout<'a> {
    pub frame: Rect,
    /// A frame before the boxes in it.
    pub boxes: Vec<Placed<'a>>,
    pub rows: Vec<PlacedRow<'a>>,
    pub groups: Vec<Group>,
    /// The top folders with no part, and the size of their boxes.
    pub quiet: Vec<(&'a TopFolder, Rect)>,
    /// The free space below each column: its x, its y and its width.
    pub below: Vec<(i32, i32, i32)>,
}

impl<'a> Layout<'a> {
    /// Places the items of the App with its frame at `x`, `y`.
    pub(super) fn new(app: &'a StableName, items: &'a [Item], more: More, x: i32, y: i32) -> Self {
        let mut layout = Layout::default();
        let mut columns: [Vec<&Item>; 3] = Default::default();
        let has_whole = items.iter().any(|item| item.whole);
        for item in items.iter().filter(|item| item.is_big()) {
            let column = if has_whole {
                match (item.whole, is_way(item)) {
                    (true, _) => 1,
                    (_, true) => 0,
                    _ => 2,
                }
            } else {
                match item.stations.first() {
                    Some(Station::Answer | Station::Data) => 1,
                    Some(Station::Page | Station::Browser) => 2,
                    _ => 0,
                }
            };
            columns[column].push(item);
        }
        let gap = if has_whole { WIDE_GAP } else { COLUMN_GAP };
        let top = y + HEAD;
        let mut left = x + PAD;
        let mut bottom = top;
        for (at, mut column) in columns.into_iter().enumerate() {
            if column.is_empty() {
                continue;
            }
            if has_whole {
                column.sort_by_key(|item| beside(item));
            } else {
                column.sort_by_key(|item| item.stations.first().copied());
            }
            let width = column.iter().map(|item| need(item)).max().unwrap_or(0);
            let mut next = top;
            let first = (layout.boxes.len(), layout.rows.len());
            for item in column {
                next = layout.item(item, left, next, width) + GAP;
            }
            if at == 0 && more.count > 0 {
                next = layout.more(app, more, left, next - GAP, width) + GAP;
            }
            if at == 1 {
                layout.align(first.0, first.1);
            }
            bottom = bottom.max(next - GAP);
            layout.below.push((left, next, width));
            left += width + gap;
        }
        for placed in &layout.boxes {
            bottom = bottom.max(on_grid(placed.rect.bottom()));
        }
        for row in &layout.rows {
            bottom = bottom.max(on_grid(row.rect.bottom()));
        }
        layout.frame = Rect {
            x,
            y,
            width: left - gap + APP_RIGHT + lanes(items) - x,
            height: bottom + APP_BOTTOM - y,
        };
        layout
    }

    /// Moves the first column down, so that the line from the way in to the
    /// answer is straight. `first` and `rows` are the first box and the first
    /// row of the second column.
    fn align(&mut self, first: usize, rows: usize) {
        let middle = |boxes: &[Placed], station: Station| {
            let found = boxes.iter().find(|placed| {
                placed.item.look == Look::Large && placed.item.stations.contains(&station)
            })?;
            Some(found.rect.y)
        };
        let (before, after) = self.boxes.split_at(first);
        let (Some(way_in), Some(answer)) = (
            middle(before, Station::WayIn),
            middle(after, Station::Answer),
        ) else {
            return;
        };
        if answer > way_in {
            for placed in &mut self.boxes[..first] {
                placed.rect.y += answer - way_in;
            }
            for row in &mut self.rows[..rows] {
                row.rect.y += answer - way_in;
            }
            for column in &mut self.below {
                column.1 += answer - way_in;
            }
        }
    }

    /// Places one item; gives the y below it.
    fn item(&mut self, item: &'a Item, x: i32, y: i32, width: i32) -> i32 {
        if item.look != Look::Frame {
            self.boxes.push(Placed {
                item,
                rect: Rect {
                    x,
                    y,
                    width,
                    height: LARGE_HEIGHT,
                },
            });
            return y + LARGE_HEIGHT;
        }
        let at = self.boxes.len();
        self.boxes.push(Placed {
            item,
            rect: Rect::default(),
        });
        let split = split(&item.items);
        let right = split.right_width();
        let lane = lane(item);
        let (left, inner) = (x + PAD + lane, width - 2 * PAD - right - lane);
        let mut next = y + HEAD;
        for big in &split.right {
            let x = left + inner + INNER_GAP;
            next = self.item(big, x, next, right - INNER_GAP) + GAP;
        }
        let beside = next - GAP;
        next = y + HEAD;
        for big in &split.above {
            next = self.item(big, left, next, inner) + GAP;
        }
        if !split.small.is_empty() {
            let (lane_left, lane_right) = split.lanes();
            let start = if split.above.is_empty() {
                next
            } else {
                next - GRID
            };
            let room = inner - lane_left - lane_right;
            next = self.small(&split.small, split.columns(), left + lane_left, start, room);
            debug_assert_eq!(next, start + split.small_rows() * SMALL_STEP);
            next += self.space_rows(item);
            next += GAP - GRID;
        }
        for big in &split.below {
            next = self.item(big, left, next, inner) + GAP;
        }
        if !split.above.is_empty() || !split.small.is_empty() || !split.below.is_empty() {
            next -= GAP - GRID;
        }
        for row in &item.rows {
            self.rows.push(PlacedRow {
                holder: &item.part,
                name: row.name.clone(),
                note: row.note.as_deref(),
                more: false,
                rect: row_at(left, next, inner),
            });
            next += ROW_STEP;
        }
        if item.more.count > 0 {
            next = self.more(&item.part, item.more, left, next, inner);
        }
        let bottom = next.max(beside) + GRID;
        self.boxes[at].rect = Rect {
            x,
            y,
            width,
            height: bottom - y,
        };
        bottom
    }

    /// The space between two rows with a line between them, for its arrow
    /// and its word; gives how much lower the last row is.
    fn space_rows(&mut self, frame: &Item) -> i32 {
        let Some(opened) = &frame.opened else {
            return 0;
        };
        let first = self.boxes.len() - frame.items.len();
        let mut lower = 0;
        for (at, placed) in self.boxes[first..].iter_mut().enumerate() {
            if at > 0 && opened.joins(&frame.items[at - 1], &frame.items[at]) {
                lower += LINE_GAP;
            }
            placed.rect.y += lower;
        }
        lower
    }

    fn more(&mut self, holder: &'a StableName, more: More, x: i32, y: i32, width: i32) -> i32 {
        self.rows.push(PlacedRow {
            holder,
            name: more.text(),
            note: None,
            more: true,
            rect: row_at(x, y, width),
        });
        y + ROW_STEP
    }

    /// Places the small boxes in rows, from the left; gives the y below.
    fn small(&mut self, items: &[&'a Item], columns: i32, x: i32, y: i32, room: i32) -> i32 {
        let width = (room - (columns - 1) * GRID) / columns / GRID * GRID;
        for (at, item) in items.iter().enumerate() {
            let (column, row) = (len(at) % columns, len(at) / columns);
            self.boxes.push(Placed {
                item,
                rect: Rect {
                    x: if column == 0 {
                        x + item.indent()
                    } else {
                        // The last column ends at the lane at the right.
                        x + room - width
                    },
                    y: y + row * SMALL_STEP + GRID - SMALL_HEIGHT / 2,
                    width: width - item.indent(),
                    height: SMALL_HEIGHT,
                },
            });
        }
        y + rows(items.len(), columns) * SMALL_STEP
    }
}

fn row_at(x: i32, y: i32, width: i32) -> Rect {
    Rect {
        x,
        y,
        width,
        height: ROW_STEP,
    }
}
