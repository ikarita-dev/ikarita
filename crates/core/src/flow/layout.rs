//! The places of a flow (33c, "The form"): `src/` with its three columns,
//! the pages with the files for the browser at the right, the quiet boxes,
//! and the stores and the services below.

use super::pairs::Pairs;
use super::source::OTHERS;
use super::texts::ROOM;
use super::{Column, FlowBox, FlowPicture};
use crate::levels::{LevelPicture, PictureBox};
use crate::places::path_places;
use crate::request::{Rect, on_grid, text_width};
use crate::tree::TopFolder;

pub(super) const LEFT: i32 = 84;
pub(super) const TOP: i32 = 60;
pub(super) const MARGIN: i32 = 24;
/// The space of a frame around the things in it, and the height of a head.
pub(super) const PAD: i32 = 12;
const HEAD: i32 = 36;
/// The lanes right of the columns, and between `src/` and the pages.
const RUNS_GAP: i32 = 36;
const ASKS_GAP: i32 = 60;
const LAST_GAP: i32 = 24;
const PAGES_GAP: i32 = 60;
/// A small box, and the space between two boxes.
const SMALL: i32 = 28;
const GAP: i32 = 8;
const CAPTION: i32 = 30;
const ROW: i32 = 24;
/// The most that a column can be high in a window of 1440 × 900 at 80 %.
pub(super) const HIGHEST: i32 = 640;
/// The tenths of a point of one character: the name of a large box, of a
/// small one, and a line of facts.
const NAME: i32 = 84;
const SMALL_NAME: i32 = 76;
pub(super) const TEXT: i32 = 66;
/// A line of facts.
pub(super) const LINE: i32 = 68;
const WIDEST: i32 = 312;
/// The border, the space and the sign of the button `5 URLs in 1 file ›`.
const BUTTON: i32 = 26;

/// One box of `src/`, with the lines that it has room for.
pub(super) struct Placed<'a> {
    pub item: &'a FlowBox,
    pub column: usize,
    pub rect: Rect,
    /// `None` for a small box.
    pub lines: Option<&'a [String]>,
    pub is_last: bool,
    /// The lane right of a helper that has another one beside it.
    pub beside: Option<i32>,
}

/// The right side of a column, and the lane beside it.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Lane {
    pub right: i32,
    /// The lane of the lines at its right side.
    pub lane: i32,
}

pub(super) struct Layout<'a> {
    pub frame: Rect,
    pub source: Rect,
    pub columns: Vec<Lane>,
    pub boxes: Vec<Placed<'a>>,
    pub caption: Option<(i32, i32)>,
    /// The row `+N more` under the helpers.
    pub more: Option<Rect>,
    pub pages: Option<Rect>,
    pub browsers: Vec<Rect>,
    pub quiet: Vec<(&'a TopFolder, Rect)>,
    pub outside: Vec<(&'a PictureBox, Rect, usize)>,
}

pub(super) fn height(lines: usize) -> i32 {
    let lines = i32::try_from(lines).unwrap_or(0);
    44 + (lines * 29 + 1) / 2
}

/// The boxes of a column, each with the number of its lines or as a small
/// one. When the column is too high, the last lines go first, then the
/// boxes with the least to say get small.
pub(super) fn sizes(items: &[&FlowBox], pairs: &Pairs) -> Vec<Option<usize>> {
    let is_small = |item: &&FlowBox| item.column == Column::Helper || item.removed;
    let mut sizes: Vec<Option<usize>> = items
        .iter()
        .map(|item| (!is_small(item)).then_some(item.lines.len()))
        .collect();
    let high = |sizes: &[Option<usize>]| -> i32 {
        let rows = (0..sizes.len()).filter(|at| !pairs.is_right(*at));
        rows.map(|at| sizes[at].map_or(SMALL, height) + GAP)
            .sum::<i32>()
            - GAP
    };
    while high(&sizes) > HIGHEST {
        // The longest box, from the bottom of the column.
        let longest = (0..items.len())
            .rev()
            .filter(|at| sizes[*at].is_some_and(|lines| lines > 2))
            .max_by_key(|at| sizes[*at]);
        if let Some(at) = longest {
            sizes[at] = sizes[at].map(|lines| lines - 1);
            continue;
        }
        let least = (0..items.len())
            .filter(|at| sizes[*at].is_some() && items[*at].column != Column::WayIn)
            .min_by_key(|at| {
                (
                    items[*at].urls,
                    items[*at].lines.len(),
                    items[*at].kind.len(),
                    items[*at].kind.as_str(),
                )
            });
        match least {
            Some(at) => sizes[at] = None,
            None => break,
        }
    }
    sizes
}

pub(super) fn width(items: &[&FlowBox], least: i32) -> i32 {
    let need = |item: &&FlowBox| {
        let small =
            22 + 21 + 14 + text_width(&item.name, SMALL_NAME) + text_width(&item.small, TEXT);
        let button = if item.column == Column::WayIn {
            BUTTON
        } else {
            0
        };
        let lines = item
            .lines
            .iter()
            .zip([button].into_iter().chain(std::iter::repeat(0)));
        let lines = lines.map(|(line, more)| text_width(line, LINE) + more);
        let large = 22 + text_width(&item.name, NAME).max(lines.max().unwrap_or(0));
        if item.column == Column::Helper {
            small
        } else {
            large.max(small)
        }
    };
    on_grid(items.iter().map(need).max().unwrap_or(0)).clamp(least, WIDEST)
}

/// The width of the path row above the frame.
fn path_width(picture: &LevelPicture) -> i32 {
    let path = path_places(picture, 0.0, 0.0);
    let ends = path.first().zip(path.last());
    // Far below the limit of a whole number.
    #[allow(clippy::cast_possible_truncation)]
    ends.map_or(0, |(first, last)| {
        let end = last.x.value() + last.width.value();
        on_grid((end - first.x.value()).ceil() as i32)
    })
}

impl<'a> Layout<'a> {
    pub(super) fn with(
        picture: &'a LevelPicture,
        flow: &'a FlowPicture,
        all: bool,
        pairs: bool,
    ) -> Self {
        let source = Rect {
            x: LEFT + PAD,
            y: TOP + HEAD,
            width: 0,
            height: 0,
        };
        let mut layout = Layout {
            frame: Rect {
                x: LEFT,
                y: TOP,
                width: 0,
                height: 0,
            },
            source,
            columns: Vec::new(),
            boxes: Vec::new(),
            caption: None,
            more: None,
            pages: None,
            browsers: Vec::new(),
            quiet: Vec::new(),
            outside: Vec::new(),
        };
        let mut bottom = layout.columns(flow, all, pairs);
        layout.source.width =
            layout.columns.last().map_or(0, |last| last.right) + LAST_GAP - source.x;
        let mut right = layout.source.right();
        let mut low = source.y;
        // The pages and the static folders have one width: no name is cut.
        let names = flow.browsers.iter();
        let names = names.map(|own| 22 + text_width(&own.name, NAME)).max();
        let least = on_grid(names.unwrap_or(0)).clamp(192, WIDEST);
        if let Some(pages) = &flow.pages {
            let wide = |name: &str, note: &str| {
                22 + 21 + 14 + text_width(name, 70) + text_width(note, TEXT)
            };
            let widths = pages
                .rows
                .iter()
                .map(|row| wide(&row.name, row.note.as_deref().unwrap_or("")));
            let name = 22 + 21 + 14 + text_width(&pages.name, NAME);
            let widths = widths.chain([name]);
            let rows =
                i32::try_from(pages.rows.len()).unwrap_or(0) + i32::from(flow.more.count > 0);
            let rect = Rect {
                x: layout.source.right() + PAGES_GAP,
                y: source.y,
                width: on_grid(widths.max().unwrap_or(0)).clamp(least, WIDEST),
                height: HEAD + rows * ROW + PAD,
            };
            (right, low) = (rect.right(), rect.bottom() + 48);
            layout.pages = Some(rect);
        }
        if let Some(pages) = layout.pages {
            bottom = bottom.max(pages.bottom());
        }
        for browser in &flow.browsers {
            let rect = Rect {
                x: layout.source.right() + PAGES_GAP,
                y: low,
                width: layout.pages.map_or(least, |pages| pages.width),
                height: height(browser.lines.len()),
            };
            right = right.max(rect.right());
            bottom = bottom.max(rect.bottom());
            low = rect.bottom() + MARGIN;
            layout.browsers.push(rect);
        }
        bottom += PAD;
        layout.frame.width = right + PAD - LEFT;
        layout.quiet(picture, &mut bottom);
        // The path row is above the frame, never wider than it.
        // The head of the frame is never cut.
        let head = picture.head.as_deref().unwrap_or_default();
        let head = on_grid(text_width(head, 74) + 24 + 48);
        let least = path_width(picture).max(head);
        layout.frame.width = layout.frame.width.max(least);
        layout.source.height = on_grid(bottom) - source.y;
        layout.frame.height = layout.source.bottom() + PAD - TOP;
        layout.outside(picture, flow, all);
        layout
    }

    /// Places the columns of `src/`; gives the y below them.
    fn columns(&mut self, flow: &'a FlowPicture, all: bool, pairs: bool) -> i32 {
        let top = self.source.y + HEAD;
        let mut columns: [Vec<&FlowBox>; 3] = Default::default();
        let is_shown =
            |item: &&FlowBox| (all || !item.removed) && !flow.hidden.contains(&item.part);
        for item in flow.boxes.iter().filter(is_shown) {
            let at = match item.column {
                Column::WayIn | Column::Helper => 0,
                Column::Answers => 1,
                Column::Asked => 2,
            };
            columns[at].push(item);
        }
        columns[0].sort_by_key(|item| {
            (
                item.column != Column::WayIn,
                item.removed,
                // The way in with the most URLs is first (33k).
                std::cmp::Reverse(if item.column == Column::WayIn {
                    item.urls
                } else {
                    0
                }),
                item.name == OTHERS,
                std::cmp::Reverse(item.users()),
                item.name.as_str(),
            )
        });
        columns[1]
            .sort_by_key(|item| (item.calls, std::cmp::Reverse(item.urls), item.name.as_str()));
        columns[2].sort_by_key(|item| (item.calls, item.name.as_str()));
        let mut x = self.source.x + PAD;
        let mut bottom = top;
        let has_answers = !columns[1].is_empty();
        for (at, items) in columns.iter().enumerate() {
            let least = if at == 0 { 192 } else { 228 };
            let pairs = Pairs::new(items, least, pairs);
            let width = pairs.width;
            let gap = if at == 0 && has_answers {
                RUNS_GAP
            } else {
                ASKS_GAP
            };
            if items.is_empty() {
                // The lanes of an empty column are the ones before it.
                let last = self.columns.last().copied().unwrap_or_default();
                self.columns.push(last);
                continue;
            }
            let mut y = top;
            let count = items.len();
            for (number, (item, size)) in items.iter().zip(sizes(items, &pairs)).enumerate() {
                if item.column == Column::Helper && number > 0 && self.caption.is_none() {
                    self.caption = Some((x, y + CAPTION - 14));
                    y += CAPTION - GAP + 6;
                }
                let high = size.map_or(SMALL, height);
                self.boxes.push(Placed {
                    item,
                    column: at,
                    rect: pairs.rect(number, x, y, high),
                    lines: size.map(|size| &item.lines[..size]),
                    is_last: number + 1 == count,
                    beside: pairs.beside(number, x),
                });
                if number + 1 == count || !pairs.is_right(number + 1) {
                    y += high + GAP;
                }
            }
            if at == 0 && flow.more_helpers.count > 0 {
                let height = ROW;
                self.more = Some(Rect {
                    x,
                    y,
                    width,
                    height,
                });
                y += ROW + GAP;
            }
            bottom = bottom.max(y - GAP);
            let lane = x + width + if gap == ASKS_GAP { 42 } else { 24 };
            self.columns.push(Lane {
                right: x + width,
                lane,
            });
            x += width + gap;
        }
        // The last lane is inside `src/`.
        let end = self.columns.last().map_or(0, |last| last.right);
        for column in self.columns.iter_mut().filter(|column| column.right == end) {
            column.lane = end + LAST_GAP / 2;
        }
        bottom
    }
}

/// The characters of the line of a large box fit in the least width.
const _: () = assert!(ROOM * 66 / 10 + 22 <= 228);
