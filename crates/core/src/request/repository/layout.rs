//! The places of the first picture (33j): the programs in the first column,
//! the libraries in the second one, each folder around its own, and at the
//! far right the Apps that no App uses and the folders with no App.

use ikarita_model::StableName;

use super::is_library;
use crate::levels::{LevelPicture, PictureBox};
use crate::places::{QUIET_HEIGHT, QUIET_STEP, quiet_width};
use crate::request::changed::More;
use crate::request::inside::{high_of, size_of};
use crate::request::layout::{HEAD, Layout, Placed, PlacedRow};
use crate::request::outside::LEFT;
use crate::request::shapes::{GRID, Rect, on_grid};
use crate::request::{Item, Look, Request};

pub(in crate::request) const TOP: i32 = 60;
const PAD: i32 = 24;
const PROGRAM: i32 = 312;
const LIBRARY: i32 = 312;
/// The lines and their words are between the two columns.
const BETWEEN: i32 = 216;
const GAP: i32 = 12;
const FRAME_GAP: i32 = 24;
const ROW: i32 = 30;
const STEP: i32 = 36;
const MORE: i32 = 24;
/// The lines from the libraries to the stores pass before the quiet boxes.
const SIDE: i32 = 72;

const FIRST: i32 = LEFT + PAD;
const SECOND: i32 = FIRST + PROGRAM + BETWEEN;

/// A large box with its kind, its name and its lines.
fn height(item: &Item) -> i32 {
    let text = item.text.as_deref().unwrap_or_default();
    let lines = i32::try_from(text.lines().count()).unwrap_or(0);
    on_grid(48 + lines * 15)
}

pub(in crate::request) fn layout<'a>(
    items: &'a [Item],
    request: &'a Request,
    picture: &'a LevelPicture,
) -> Layout<'a> {
    let mut layout = Layout::default();
    let Some(own) = &request.repository else {
        return layout;
    };
    // The free y of each column.
    let mut free = [TOP, TOP];
    let columns = [FIRST, SECOND];
    let is_alone = |item: &&Item| own.alone.contains(&item.part);
    for item in items.iter().filter(|item| !is_alone(item)) {
        if item.look != Look::Frame {
            let at = usize::from(is_library(item));
            free[at] = place(&mut layout, item, columns[at], free[at]) + FRAME_GAP - GAP;
            continue;
        }
        let (libraries, programs): (Vec<&Item>, Vec<&Item>) =
            item.items.iter().partition(|own| is_library(own));
        let kinds = [programs, libraries];
        let used: Vec<usize> = (0..2).filter(|at| !kinds[*at].is_empty()).collect();
        let (Some(&first), Some(&last)) = (used.first(), used.last()) else {
            continue;
        };
        let top = used.iter().map(|at| free[*at]).max().unwrap_or(TOP);
        let number = layout.boxes.len();
        let rect = Rect {
            x: columns[first] - PAD,
            y: top,
            width: columns[last] + LIBRARY + PAD - (columns[first] - PAD),
            height: 0,
        };
        layout.boxes.push(Placed { item, rect });
        let hidden = own.hidden.get(&item.part).copied().unwrap_or_default();
        let mut bottom = top;
        for at in used {
            let mut next = top + HEAD;
            for own in &kinds[at] {
                next = place(&mut layout, own, columns[at], next);
            }
            let more = [hidden.0, hidden.1][at];
            if more.count > 0 {
                next = more_row(&mut layout, &item.part, more, columns[at], next);
            }
            bottom = bottom.max(next - GAP / 2);
        }
        let bottom = on_grid(bottom) + GRID;
        layout.boxes[number].rect.height = bottom - top;
        free[first..=last].fill(bottom + FRAME_GAP);
    }
    let rects = || layout.boxes.iter().map(|placed| placed.rect);
    let right = rects().map(|rect| rect.right()).max().unwrap_or(FIRST);
    let bottom = rects().map(|rect| rect.bottom()).max().unwrap_or(TOP);
    layout.frame = Rect {
        x: LEFT,
        y: TOP,
        width: right - LEFT,
        height: bottom - TOP,
    };
    let alone: Vec<&Item> = items.iter().filter(is_alone).collect();
    let widths = alone
        .iter()
        .map(|item| quiet_width(&item.name, item.text.as_deref()));
    let quiet = picture.quiet.iter();
    let widths = widths.chain(quiet.map(|own| quiet_width(&own.name, Some(&own.text))));
    let width = on_grid(widths.max().unwrap_or(0));
    // One column as high as the screen is for a picture of this width.
    let high = high_of(right + SIDE + width) - 2 * GRID;
    let rows = (bottom.max(high) - TOP) / QUIET_STEP;
    let mut rects = (0..).map(|at| Rect {
        x: on_grid(right + SIDE) + at / rows * (width + GAP),
        y: TOP + at % rows * QUIET_STEP,
        width,
        height: QUIET_HEIGHT,
    });
    for (item, rect) in alone.into_iter().zip(rects.by_ref()) {
        layout.boxes.push(Placed { item, rect });
    }
    for (folder, rect) in picture.quiet.iter().zip(rects) {
        layout.quiet.push((folder, rect));
    }
    layout
}

/// The tables and the services below the folders, or below the quiet boxes
/// too when the picture is larger then: a wider row has more of them.
pub(in crate::request) fn outside_boxes<'a>(
    layout: &Layout,
    place: impl Fn(&Rect) -> Vec<(&'a PictureBox, Rect)>,
) -> Vec<(&'a PictureBox, Rect)> {
    let quiet = layout.quiet.iter().map(|(_, rect)| *rect);
    let rects: Vec<Rect> = quiet
        .chain(layout.boxes.iter().map(|placed| placed.rect))
        .collect();
    // With no library, the boxes are below its free column too.
    let right = rects.iter().map(Rect::right).max().unwrap_or(0);
    let right = right.max(SECOND + LIBRARY + PAD);
    let bottom = rects.iter().map(Rect::bottom).max().unwrap_or(0);
    let wide = Rect {
        width: right - layout.frame.x,
        height: bottom - layout.frame.y,
        ..layout.frame
    };
    let size = |placed: &[(&PictureBox, Rect)]| {
        let low = placed.iter().map(|(_, rect)| rect.bottom()).max();
        size_of(right, bottom.max(low.unwrap_or(0)))
    };
    let (own, other) = (place(&layout.frame), place(&wide));
    if size(&other) > size(&own) {
        other
    } else {
        own
    }
}

/// Places one App; gives the y below it.
fn place<'a>(layout: &mut Layout<'a>, item: &'a Item, x: i32, y: i32) -> i32 {
    let is_small = is_library(item);
    let rect = Rect {
        x,
        y,
        width: if is_small { LIBRARY } else { PROGRAM },
        height: if is_small { ROW } else { height(item) },
    };
    layout.boxes.push(Placed { item, rect });
    match is_small {
        true => y + STEP,
        false => rect.bottom() + GAP,
    }
}

fn more_row<'a>(
    layout: &mut Layout<'a>,
    holder: &'a StableName,
    more: More,
    x: i32,
    y: i32,
) -> i32 {
    layout.rows.push(PlacedRow {
        holder,
        name: more.text(),
        note: None,
        more: true,
        rect: Rect {
            x,
            y,
            width: LIBRARY,
            height: MORE,
        },
    });
    y + MORE + GAP
}

/// The libraries of a frame that has programs too: a line to the folder ends
/// at them, and not at the border of the frame.
pub(in crate::request) fn column(layout: &Layout, frame: &StableName) -> Option<Rect> {
    let mut boxes = layout.boxes.iter();
    let item = boxes.find(|own| own.item.part == *frame)?.item;
    if item.items.iter().all(is_library) {
        return None;
    }
    let inside = |part: &StableName| item.items.iter().any(|own| own.part == *part);
    let boxes = layout.boxes.iter();
    let own = boxes.filter(|own| is_library(own.item) && inside(&own.item.part));
    let rects = own.map(|own| own.rect);
    let more = layout
        .rows
        .iter()
        .filter(|row| row.holder == frame && row.rect.x >= SECOND);
    let all = rects.chain(more.map(|row| row.rect)).reduce(|a, b| Rect {
        x: a.x,
        y: a.y,
        width: a.width,
        height: b.bottom().max(a.bottom()) - a.y,
    })?;
    Some(Rect {
        x: all.x - GRID,
        width: all.width + GRID,
        ..all
    })
}
