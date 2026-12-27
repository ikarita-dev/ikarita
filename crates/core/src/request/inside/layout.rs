//! The places of the picture of an open folder (33i): who asks it, the
//! folder, what it uses, from the left to the right.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::StableName;

use super::Inside;
use crate::levels::{LevelPicture, PictureBox};
use crate::request::layout::{HEAD, Layout, Placed, PlacedRow, TEXT};
use crate::request::outside::{self, LEFT, Notes, TOP};
use crate::request::shapes::{GRID, Rect, on_grid, text_width};
use crate::request::{Item, Look, Request};

const NAME: i32 = 82;
/// The icon, the sides and the space between the name and the words.
const ROOM: i32 = 62;
const LEAST: i32 = 252;
const MOST: i32 = 456;
/// The same for a box at a side: it has no line for a description.
const MOST_BESIDE: i32 = 540;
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

fn need(item: &Item) -> i32 {
    let text = item
        .text
        .as_deref()
        .map_or(0, |text| text_width(text, TEXT));
    let about = item
        .about
        .as_deref()
        .map_or(0, |text| text_width(text, TEXT) + 24);
    let own = (text_width(&item.name, NAME) + text + ROOM).max(about);
    let inside = item.items.iter().map(need).max().unwrap_or(0) + 2 * PAD;
    let head = if item.look == Look::Frame {
        own + 72
    } else {
        own
    };
    on_grid(head.max(if item.items.is_empty() { 0 } else { inside }))
}

struct Column<'a> {
    layout: Layout<'a>,
    joined: Joined<'a>,
}

impl<'a> Column<'a> {
    /// Places the items one below the other; gives the y below the last one.
    fn place(&mut self, items: &'a [Item], x: i32, y: i32, width: i32) -> i32 {
        let mut next = y;
        let mut last: Option<&Item> = None;
        for item in items {
            if let Some(last) = last {
                let is_frame = |item: &Item| item.look == Look::Frame;
                let ends = (&last.part, &item.part);
                if is_frame(last) || is_frame(item) {
                    next += FRAME_GAP;
                } else if self.joined.contains(&ends) || self.joined.contains(&(ends.1, ends.0)) {
                    next += LINE_GAP;
                }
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

fn width_of(items: &[Item], most: i32) -> i32 {
    items.iter().map(need).max().unwrap_or(0).clamp(LEAST, most)
}

/// The frame of the open folder with its rows, and the boxes at its sides.
pub(in crate::request) fn layout<'a>(
    open: &'a StableName,
    items: &'a [Item],
    request: &'a Request,
    inside: &'a Inside,
    picture: &'a LevelPicture,
) -> Layout<'a> {
    let lines = picture.lines.iter().zip(&request.lines);
    let shown = lines.filter(|(_, look)| !look.quiet);
    let mut column = Column {
        layout: Layout::default(),
        joined: shown.map(|(line, _)| (&line.from, &line.to)).collect(),
    };
    let mut x = LEFT;
    if !inside.left.is_empty() {
        let width = width_of(&inside.left, MOST_BESIDE);
        column.place(&inside.left, x, TOP + HEAD, width);
        x += width + COLUMN_GAP;
    }
    let width = width_of(items, MOST) + 2 * PAD;
    let mut bottom = column.place(items, x + PAD, TOP + HEAD, width - 2 * PAD);
    if request.more.count > 0 {
        let text = request.more.text();
        bottom = column.more(open, text, x + PAD, bottom, width - 2 * PAD);
    }
    column.layout.frame = Rect {
        x,
        y: TOP,
        width,
        height: bottom + 2 * GRID - TOP,
    };
    if !inside.right.is_empty() {
        let own = width_of(&inside.right, MOST_BESIDE);
        column.place(&inside.right, x + width + COLUMN_GAP, TOP, own);
    }
    column.layout
}

/// The tables, the services and the other Apps, below the whole picture.
pub(in crate::request) fn outside_boxes<'a>(
    picture: &LevelPicture,
    boxes: &[&'a PictureBox],
    middles: &BTreeMap<&StableName, Vec<i32>>,
    layout: &Layout,
    notes: &Notes,
) -> Vec<(&'a PictureBox, Rect)> {
    let rects = layout.boxes.iter().map(|placed| placed.rect);
    let all = rects.fold(layout.frame, |all, rect| {
        let (x, y) = (all.x.min(rect.x), all.y.min(rect.y));
        Rect {
            x,
            y,
            width: all.right().max(rect.right()) - x,
            height: all.bottom().max(rect.bottom()) - y,
        }
    });
    outside::place(picture, boxes, middles, &all, notes)
}
