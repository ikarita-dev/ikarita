//! The places of the frames and the boxes of an App (33b, "The core"): the
//! columns from the way in to the pages, the rows of each column, and what
//! is inside each frame.

use ikarita_model::{StableName, Station};

use super::shapes::{GRID, Rect, on_grid, text_width};
use super::{Item, Look};
use crate::places::{Block, QUIET_HEIGHT, quiet_width};
use crate::tree::TopFolder;

mod sizes;

use sizes::{len, need, rows, split};

/// A large box: the kind word, the name, the facts and the button.
pub(super) const LARGE_HEIGHT: i32 = 96;
const LARGE_WIDTH: i32 = 228;
/// A small box, on a step of three lines of the grid: its middle is on one.
const SMALL_HEIGHT: i32 = 30;
const SMALL_STEP: i32 = 36;
/// A file with no box of its own.
const ROW_STEP: i32 = 24;
/// The head of a frame, and the space inside its other sides.
pub(super) const HEAD: i32 = 48;
const PAD: i32 = 24;
/// The space between two columns: a line with its word passes there.
const COLUMN_GAP: i32 = 84;
/// The space between two large items of a column.
const GAP: i32 = 48;
/// The lanes beside the small boxes between two stations: the lines from
/// one to the other, with their words, are at the left.
const LANE_LEFT: i32 = 96;
const LANE_RIGHT: i32 = 36;
/// The lanes inside the frame of the App, right of its columns and below.
const APP_RIGHT: i32 = 48;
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

/// The boxes, the rows and the frame of one App.
#[derive(Debug, Default)]
pub(super) struct Layout<'a> {
    pub frame: Rect,
    /// A frame before the boxes in it.
    pub boxes: Vec<Placed<'a>>,
    pub rows: Vec<PlacedRow<'a>>,
    /// The top folders with no part, and the size of their boxes.
    pub quiet: Vec<(&'a TopFolder, Rect)>,
}

impl<'a> Layout<'a> {
    /// Places the items of the App with its frame at `x`, `y`.
    pub(super) fn new(app: &'a StableName, items: &'a [Item], more: usize, x: i32, y: i32) -> Self {
        let mut layout = Layout::default();
        let mut columns: [Vec<&Item>; 3] = Default::default();
        for item in items.iter().filter(|item| item.is_big()) {
            let column = match item.stations.first() {
                Some(Station::Answer | Station::Data) => 1,
                Some(Station::Page | Station::Browser) => 2,
                _ => 0,
            };
            columns[column].push(item);
        }
        let top = y + HEAD;
        let mut left = x + PAD;
        let mut bottom = top;
        for (at, mut column) in columns.into_iter().enumerate() {
            if column.is_empty() {
                continue;
            }
            column.sort_by_key(|item| item.stations.first().copied());
            let width = column.iter().map(|item| need(item)).max().unwrap_or(0);
            let mut next = top;
            let first = (layout.boxes.len(), layout.rows.len());
            for item in column {
                next = layout.item(item, left, next, width) + GAP;
            }
            if at == 0 && more > 0 {
                next = layout.more(app, more, left, next - GAP, width) + GAP;
            }
            if at == 1 {
                layout.align(first.0, first.1);
            }
            bottom = bottom.max(next - GAP);
            left += width + COLUMN_GAP;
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
            width: left - COLUMN_GAP + APP_RIGHT - x,
            height: bottom + APP_BOTTOM - y,
        };
        layout
    }

    /// Places the quiet boxes at the right in the frame, where no line
    /// passes (33a, D759): the top folders with no part, and the parts at the
    /// top that are no station, together in the order of the list. `size`
    /// gives the size of the picture for a size of the frame.
    pub(super) fn quiet(
        &mut self,
        items: &'a [Item],
        folders: &'a [TopFolder],
        size: impl Fn(i32, i32) -> (f64, f64),
    ) {
        let mut all: Vec<(bool, bool, &str, Result<&'a Item, &'a TopFolder>)> = items
            .iter()
            .filter(|item| !item.is_big())
            .map(|item| {
                let is_file = !item.name.ends_with('/');
                (item.removed, is_file, item.name.as_str(), Ok(item))
            })
            .chain(
                folders
                    .iter()
                    .map(|f| (false, false, f.name.as_str(), Err(f))),
            )
            .collect();
        if all.is_empty() {
            return;
        }
        all.sort_by_key(|(removed, is_file, name, _)| (*removed, *is_file, *name));
        let widths = all.iter().map(|(.., name, one)| {
            let text = match one {
                Ok(item) => item.text.as_deref(),
                Err(folder) => folder.word.as_deref(),
            };
            quiet_width(name, text)
        });
        let width = on_grid(widths.max().unwrap_or(0));
        let frame = self.frame;
        let block = Block::best(all.len(), width, f64::from(frame.height), |more, least| {
            size(frame.width + more, frame.height.max(least))
        });
        for (number, (.., one)) in all.into_iter().enumerate() {
            let (x, y) = block.at(number);
            let rect = Rect {
                x: frame.right() + x,
                y: frame.y + y,
                width,
                height: QUIET_HEIGHT,
            };
            match one {
                Ok(item) => self.boxes.push(Placed { item, rect }),
                Err(folder) => self.quiet.push((folder, rect)),
            }
        }
        self.frame.width = on_grid(frame.width + block.width);
        self.frame.height = on_grid(frame.height.max(block.height));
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
        let (left, inner) = (x + PAD, width - 2 * PAD);
        let split = split(&item.items);
        let mut next = y + HEAD;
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
        if item.more > 0 {
            next = self.more(&item.part, item.more, left, next, inner);
        }
        let bottom = next + GRID;
        self.boxes[at].rect = Rect {
            x,
            y,
            width,
            height: bottom - y,
        };
        bottom
    }

    fn more(&mut self, holder: &'a StableName, more: usize, x: i32, y: i32, width: i32) -> i32 {
        self.rows.push(PlacedRow {
            holder,
            name: format!("+{more} more"),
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
                        x
                    } else {
                        // The last column ends at the lane at the right.
                        x + room - width
                    },
                    y: y + row * SMALL_STEP + GRID - SMALL_HEIGHT / 2,
                    width,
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
