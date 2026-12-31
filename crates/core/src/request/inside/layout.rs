//! The places of the picture of an open folder (33i): who asks it, the
//! folder, what it uses, from the left to the right.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::StableName;

use super::Inside;
use super::sides::low;
use crate::levels::{LevelPicture, PictureBox};
use crate::places::{QUIET_HEIGHT, QUIET_STEP};
use crate::request::layout::{HEAD, Layout, Placed, PlacedRow, TEXT};
use crate::request::numbers::count;
use crate::request::outside::{self, LEFT, Notes, TOP};
use crate::request::shapes::{GRID, Rect, on_grid, text_width};
use crate::request::{Item, Look, Request};

const NAME: i32 = 82;
/// The icon, the sides and the space between the name and the words.
const ROOM: i32 = 62;
const LEAST: i32 = 252;
const MOST: i32 = 540;
/// The room at the two sides of the rows: the lines pass there.
const PAD: i32 = 36;
const LOW: i32 = 30;
const TALL: i32 = 54;
/// The space between two rows with a line between them.
const LINE_GAP: i32 = 24;
const COLUMN_GAP: i32 = 108;
const FRAME_GAP: i32 = 24;
const MORE: i32 = 24;

type Joined<'a> = BTreeSet<(&'a StableName, &'a StableName)>;

fn need(item: &Item, with_about: bool) -> i32 {
    let text = item
        .text
        .as_deref()
        .map_or(0, |text| text_width(text, TEXT));
    let about = item
        .about
        .as_deref()
        .filter(|_| with_about)
        .map_or(0, |text| text_width(text, TEXT) + 24);
    let own = (text_width(&item.name, NAME) + text + ROOM).max(about);
    let inside = item
        .items
        .iter()
        .map(|own| need(own, with_about))
        .max()
        .unwrap_or(0)
        + 2 * PAD;
    let head = if item.look == Look::Frame {
        own + 72
    } else {
        own
    };
    on_grid(head.max(if item.items.is_empty() { 0 } else { inside }))
}

/// The width of a letter in the head of a folder.
const HEAD_LETTER: i32 = 7;

/// The words of a row that have room beside its name: the first ones when
/// all of them have none. The page shows no word that has no room.
pub(super) fn fitting(name: &str, text: Option<String>, short_urls: bool) -> Option<String> {
    let has_room = |text: &str| text_width(name, NAME) + text_width(text, TEXT) + ROOM <= MOST;
    let text = text?;
    let parts = [Some(text.as_str())].into_iter();
    let parts = parts.chain(text.split(" · ").map(Some)).flatten();
    let mut parts = parts.into_iter();
    let whole = parts.next().filter(|text| has_room(text));
    // `2 URLs · reads 3 tables` says more than one of the two addresses.
    let short = || {
        let (urls, other) = text.split_once(" · ")?;
        let more = urls
            .rsplit_once(" +")
            .map_or(Some(0), |own| own.1.parse().ok())?;
        let is_url = urls.split(' ').any(|word| word.starts_with('/'));
        let text = format!("{} · {other}", count(more + 1, "URL", "URLs"));
        (short_urls && is_url && has_room(&text)).then_some(text)
    };
    let whole = whole.map(str::to_owned).or_else(short);
    let own = whole.or_else(|| parts.find(|text| has_room(text)).map(str::to_owned));
    Some(own.unwrap_or_else(|| text.clone()))
}

pub(super) struct Column<'a> {
    layout: Layout<'a>,
    joined: Joined<'a>,
}

impl<'a> Column<'a> {
    /// The height of a column with only these items.
    pub(super) fn height(items: &[Item]) -> i32 {
        let column = Column {
            layout: Layout::default(),
            joined: Joined::new(),
        };
        column.heights(items).iter().sum()
    }

    /// The height that each item takes below the one before it.
    pub(super) fn heights(&self, items: &'a [Item]) -> Vec<i32> {
        let mut found = Vec::new();
        let mut before = 0;
        let mut last: Option<&Item> = None;
        let mut scratch = Column {
            layout: Layout::default(),
            joined: self.joined.clone(),
        };
        for item in items {
            let mut next = before;
            if let Some(last) = last {
                next += self.gap(last, item);
            }
            next = scratch.item(item, 0, next, LEAST);
            found.push(next - before);
            before = next;
            last = Some(item);
        }
        found
    }

    /// The space more between two items.
    fn gap(&self, last: &Item, item: &Item) -> i32 {
        let is_frame = |item: &Item| item.look == Look::Frame;
        let ends = (&last.part, &item.part);
        if is_frame(last) || is_frame(item) {
            FRAME_GAP
        } else if self.joined.contains(&ends) || self.joined.contains(&(ends.1, ends.0)) {
            LINE_GAP
        } else {
            0
        }
    }

    /// Places the items one below the other; gives the y below the last one.
    pub(super) fn place(&mut self, items: &'a [Item], x: i32, y: i32, width: i32) -> i32 {
        let mut next = y;
        let mut last: Option<&Item> = None;
        for item in items {
            if let Some(last) = last {
                next += self.gap(last, item);
            }
            next = self.item(item, x, next, width);
            last = Some(item);
        }
        next
    }

    fn item(&mut self, item: &'a Item, x: i32, y: i32, width: i32) -> i32 {
        let at = self.layout.boxes.len();
        let mut rect = Rect {
            x,
            y: y - LOW / 2 + GRID,
            width,
            height: if item.about.is_some() { TALL } else { LOW },
        };
        if item.look == Look::Small {
            self.layout.boxes.push(Placed { item, rect });
            return y + on_grid(rect.height);
        }
        rect.y = y;
        self.layout.boxes.push(Placed { item, rect });
        let mut next = self.place(&item.items, x + PAD, y + HEAD, width - 2 * PAD);
        if item.more.count > 0 {
            next = self.more(&item.part, item.more.text(), x + PAD, next, width - 2 * PAD);
        }
        self.layout.boxes[at].rect.height = next + GRID - y;
        next + GRID
    }

    fn more(&mut self, holder: &'a StableName, name: String, x: i32, y: i32, width: i32) -> i32 {
        self.layout.rows.push(PlacedRow {
            holder,
            name,
            note: None,
            more: true,
            rect: Rect {
                x,
                y,
                width,
                height: MORE,
            },
        });
        y + MORE
    }
}

pub(super) fn width_of(items: &[Item], with_about: bool) -> i32 {
    let widths = items.iter().map(|item| match item.look {
        Look::Frame => need(item, with_about).min(MOST + 2 * PAD),
        _ => need(item, with_about).min(MOST),
    });
    widths.max().unwrap_or(0).max(LEAST)
}

/// The width of a picture with these rows and sides.
pub(super) fn wide_of(left: &[Item], items: &[Item], right: &[Item]) -> i32 {
    let sides = [left, right].into_iter().filter(|side| !side.is_empty());
    let sides: i32 = sides.map(|side| width_of(side, true) + COLUMN_GAP).sum();
    LEFT + sides + width_of(items, true) + 2 * PAD
}

/// The width of the rows that gives room for the head of a folder of a crate:
/// `module webhook_receiver · 3 URLs · 5 tables · 3 inside`.
fn head_width(open: &StableName, inside: &Inside) -> i32 {
    let name = open.as_str();
    if !open.is_module() && !open.is_crate() && !open.is_go_package() {
        return 0;
    }
    let label = open.key().rsplit("::").next().unwrap_or(name);
    let word = if open.is_go_package() { 10 } else { 6 };
    let words = word + "  · 10 inside".len() + label.chars().count();
    let words = words + inside.numbers().chars().count();
    let words = i32::try_from(words).unwrap_or(i32::MAX / HEAD_LETTER);
    on_grid(words * HEAD_LETTER).min(MOST)
}

/// The frame of the open folder with its rows, and the boxes at its sides. The
/// rows of the picture with each file are in so many columns.
pub(in crate::request) fn layout<'a>(
    open: &'a StableName,
    items: &'a [Item],
    request: &'a Request,
    inside: &'a Inside,
    picture: &'a LevelPicture,
    columns: usize,
) -> Layout<'a> {
    let lines = picture.lines.iter().zip(&request.lines);
    let shown = lines.filter(|(_, look)| !look.quiet);
    let mut column = Column {
        layout: Layout::default(),
        joined: shown.map(|(line, _)| (&line.from, &line.to)).collect(),
    };
    let mut x = LEFT;
    if !inside.left.is_empty() {
        let width = width_of(&inside.left, true);
        column.place(&inside.left, x, TOP + HEAD + low(items, inside), width);
        x += width + COLUMN_GAP;
    }
    let start = (x + PAD, TOP + HEAD);
    let (width, mut bottom) = match columns {
        0 | 1 => {
            let width = width_of(items, true).max(head_width(open, inside));
            (width, column.place(items, start.0, start.1, width))
        }
        _ => column.in_columns(items, inside.first, columns, start),
    };
    let width = width + 2 * PAD;
    if request.more.count > 0 {
        let text = request.more.text();
        bottom = column.more(open, text, x + PAD, bottom, width - 2 * PAD);
    }
    // The top folders of a crate with no part, below its rows (33a, D759).
    let last = bottom + GRID;
    for (at, folder) in (0_i32..).zip(&picture.quiet) {
        let wide = (width - 2 * PAD - GRID) / 2;
        let rect = Rect {
            x: x + PAD + at % 2 * (wide + GRID),
            y: last + at / 2 * QUIET_STEP,
            width: wide,
            height: QUIET_HEIGHT,
        };
        bottom = rect.y + QUIET_STEP;
        column.layout.quiet.push((folder, rect));
    }
    column.layout.frame = Rect {
        x,
        y: TOP,
        width,
        height: bottom + 2 * GRID - TOP,
    };
    if !inside.right.is_empty() {
        let own = width_of(&inside.right, true);
        column.place(&inside.right, x + width + COLUMN_GAP, TOP, own);
    }
    column.layout
}

/// The place of a picture on a screen of 1440: the picture is as large as it
/// fits there.
const SCREEN: (i32, i32) = (1180, 780);

/// The height of a picture of this width that fills this screen.
pub(in crate::request) fn high_of(width: i32) -> i32 {
    width * SCREEN.1 / SCREEN.0
}

/// How large a picture of this size is on this screen, in percent.
pub(in crate::request) fn size_of(right: i32, bottom: i32) -> i32 {
    (SCREEN.0 * 100 / right.max(1)).min(SCREEN.1 * 100 / bottom.max(1))
}
/// The boxes leave their place below the picture only for a picture that is
/// this much larger, in percent.
const BETTER: i32 = 5;

/// The tables, the services and the other Apps, below the picture; or, when
/// the picture is larger then, below the open folder beside the boxes at the
/// right, or in the column of these boxes.
pub(in crate::request) fn outside_boxes<'a>(
    picture: &LevelPicture,
    boxes: &[&'a PictureBox],
    middles: &BTreeMap<&StableName, Vec<i32>>,
    layout: &Layout,
    notes: &Notes,
) -> Vec<(&'a PictureBox, Rect)> {
    let hold = |all: Rect, rect: Rect| {
        let (x, y) = (all.x.min(rect.x), all.y.min(rect.y));
        Rect {
            x,
            y,
            width: all.right().max(rect.right()) - x,
            height: all.bottom().max(rect.bottom()) - y,
        }
    };
    let rects = || layout.boxes.iter().map(|placed| placed.rect);
    let end = layout.frame.right();
    let all = rects().fold(layout.frame, hold);
    let near = rects().filter(|rect| rect.x < end).fold(layout.frame, hold);
    let right = rects().filter(|rect| rect.x > end).reduce(hold);
    // With no box at the right, a column of two boxes or of one box.
    let column = |width: i32| Rect {
        x: end + COLUMN_GAP,
        y: TOP,
        width,
        height: -outside::BELOW,
    };
    let sides = match right {
        Some(right) => vec![near, right],
        None => vec![near, column(MOST), column(LEAST)],
    };
    // How large the picture is with the boxes, in percent.
    let size = |placed: &[(&PictureBox, Rect)]| {
        let whole = placed.iter().map(|(_, rect)| *rect).fold(all, hold);
        size_of(whole.right(), whole.bottom())
    };
    let place = |frame: &Rect| outside::place(picture, boxes, middles, frame, notes);
    let mut best = place(&all);
    let mut least = size(&best) + BETTER;
    for frame in sides {
        let other = place(&frame);
        if size(&other) >= least {
            least = size(&other) + 1;
            best = other;
        }
    }
    best
}
