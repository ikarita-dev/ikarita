//! The places of the first picture (33j): the programs in the first column,
//! the libraries in the second one, each folder around its own, and at the
//! far right the Apps that no App uses and the folders with no App.

use ikarita_model::StableName;

use super::is_library;
use super::items::LIBRARIES;
use super::services::{Services, around};
use crate::levels::{LevelPicture, PictureBox};
use crate::places::{QUIET_HEIGHT, QUIET_STEP, quiet_width};
use crate::request::changed::More;
use crate::request::inside::{high_of, size_of};
use crate::request::layout::{Group, HEAD, Layout, Placed, PlacedRow};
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
/// The quiet frame around the libraries beside programs.
const INNER: i32 = 12;
const INNER_HEAD: i32 = 36;
/// The space between two columns of libraries.
const APART: i32 = 36;
/// The lines from the libraries to the stores pass before the quiet boxes.
const SIDE: i32 = 72;

const FIRST: i32 = LEFT + PAD;
const SECOND: i32 = FIRST + PROGRAM + BETWEEN;

/// The middles of the programs and of the libraries.
pub(in crate::request) const MIDDLES: [i32; 2] = [FIRST + PROGRAM / 2, SECOND + LIBRARY / 2];

/// A large box with its kind, its name and its lines.
fn height(item: &Item) -> i32 {
    let text = item.text.as_deref().unwrap_or_default();
    let lines = i32::try_from(text.lines().count()).unwrap_or(0);
    on_grid(48 + lines * 15)
}

/// The places of the programs and of the libraries. The picture with all of
/// them has the libraries of a long list in more columns: the ones of the
/// short picture keep their places in the first column.
pub(in crate::request) fn layout<'a>(
    items: &'a [Item],
    request: &'a Request,
    picture: &'a LevelPicture,
    wide: usize,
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
        let rows = libraries.len().div_ceil(wide).max(LIBRARIES);
        let wider = libraries.len().div_ceil(rows).max(1) - 1;
        let wider = i32::try_from(wider).unwrap_or(0) * (LIBRARY + APART);
        let kinds = [programs, libraries];
        let used: Vec<usize> = (0..2).filter(|at| !kinds[*at].is_empty()).collect();
        let (Some(&first), Some(&last)) = (used.first(), used.last()) else {
            continue;
        };
        let top = used.iter().map(|at| free[*at]).max().unwrap_or(TOP);
        let number = layout.boxes.len();
        let text = own.libraries.get(&item.part);
        let rect = Rect {
            x: columns[first] - PAD,
            y: top,
            width: columns[last] + LIBRARY + wider + PAD - (columns[first] - PAD)
                + if text.is_some() { INNER } else { 0 },
            height: 0,
        };
        layout.boxes.push(Placed { item, rect });
        let hidden = own.hidden.get(&item.part).copied().unwrap_or_default();
        let mut bottom = top;
        for at in used {
            let text = text.filter(|_| at == 1);
            let mut next = top + HEAD + if text.is_some() { INNER_HEAD } else { 0 };
            let first = next;
            let mut low = first;
            for (number, app) in kinds[at].iter().enumerate() {
                let mut x = columns[at];
                if at == 1 {
                    x += i32::try_from(number / rows).unwrap_or(0) * (LIBRARY + APART);
                    next = if number % rows == 0 { first } else { next };
                }
                next = place(&mut layout, app, x, next);
                low = low.max(next);
            }
            next = low;
            let more = [hidden.0, hidden.1][at];
            if more.count > 0 {
                next = more_row(&mut layout, &item.part, more, columns[at], next);
            }
            if let Some(text) = text {
                // A joined line ends at the libraries, and not at the folder.
                let rect = around(&Rect {
                    x: SECOND,
                    y: first,
                    width: LIBRARY + wider,
                    height: next - GAP / 2 - first,
                });
                layout.groups.push(Group {
                    end: item.part.clone(),
                    text: text.clone(),
                    rect,
                });
                next = rect.bottom() + GAP;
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
    services: Option<&Services>,
    boxes: &[&'a PictureBox],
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
        let far = placed.iter().map(|(_, rect)| rect.right()).max();
        size_of(
            right.max(far.unwrap_or(0) + GRID),
            bottom.max(low.unwrap_or(0) + GRID),
        )
    };
    let all = [layout.frame, wide].into_iter();
    let all = all.flat_map(|frame| match services {
        Some(own) => own.places(boxes, &frame, &place),
        None => vec![place(&frame)],
    });
    // The first one of two with the same size.
    all.reduce(|best, own| if size(&own) > size(&best) { own } else { best })
        .unwrap_or_default()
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
