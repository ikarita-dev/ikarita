//! The boxes outside the App in the picture of a request: the databases,
//! the services, the jobs and the other Apps, below the frame of the App
//! (33a, "The order").

use std::collections::BTreeMap;

use ikarita_model::StableName;

use super::shapes::{GRID, Rect, on_grid, text_width};
use crate::levels::{Band, LevelPicture, PictureBox};
use crate::places::outside_size;

/// The words on the boxes outside the App.
pub(super) type Notes = BTreeMap<StableName, String>;

/// The space between the frame of the App and the boxes below it.
pub(super) const BELOW: i32 = 60;
pub(super) const GAP: i32 = 36;
const ROW_GAP: i32 = 36;
/// The room of the sides of the frame, and of the path above it with the
/// last margin.
pub(super) const SIDES: i32 = LEFT + MARGIN;
pub(super) const ABOVE: i32 = TOP + MARGIN;
/// The place of the frame: the line of the request is at its left.
pub(super) const LEFT: i32 = 84;
pub(super) const TOP: i32 = 84;
pub(super) const MARGIN: i32 = 24;

/// The boxes below the App in rows of this width: the stores, then the
/// others. With more than two rows, the others start in the last row of the
/// stores: fewer rows show the picture larger.
fn in_rows<T>(items: Vec<T>, width: i32, size: impl Fn(&T) -> (bool, i32)) -> Vec<Vec<T>> {
    let fill = |is_mixed: bool| {
        let mut rows: Vec<(i32, bool, usize)> = Vec::new();
        for item in &items {
            let (small, wide) = size(item);
            match rows.last_mut() {
                Some((used, kind, count))
                    if *used + wide <= width && (is_mixed || *kind == small) =>
                {
                    *used += wide + GAP;
                    *count += 1;
                }
                _ => rows.push((wide + GAP, small, 1)),
            }
        }
        rows
    };
    let apart = fill(false);
    let rows = if apart.len() > 2 { fill(true) } else { apart };
    let mut items = items.into_iter();
    rows.iter()
        .map(|(_, _, count)| items.by_ref().take(*count).collect())
        .collect()
}

/// The room for the words of a service: its box has no line of facts.
const NOTE: i32 = 14;
const NOTE_LINE: i32 = 16;
/// The width of ten letters of these words, and the room beside them.
const NOTE_LETTERS: i32 = 72;
const NOTE_SIDES: i32 = 44;

fn note(item: &PictureBox, notes: &Notes) -> i32 {
    let words = notes.get(&item.part);
    let lines = words.map_or(0, |words| words.matches('\n').count());
    match item.outside && words.is_some() {
        true => NOTE,
        // The names of the tables (33i).
        false => i32::try_from(lines).unwrap_or(0) * NOTE_LINE,
    }
}

/// About the height of the boxes below a frame of this width.
pub(super) fn height(boxes: &[PictureBox], width: i32, notes: &Notes) -> i32 {
    let mut below: Vec<bool> = boxes
        .iter()
        .filter(|item| item.band != Band::Code)
        .map(|item| item.band.is_outside())
        .collect();
    below.sort_unstable();
    let rows = in_rows(below, width, |&small| {
        (small, if small { 210 } else { 204 })
    });
    let all: i32 = rows
        .iter()
        .map(|row| if row[0] { 60 } else { 96 } + ROW_GAP)
        .sum();
    let more = boxes.iter().map(|item| note(item, notes)).max();
    if all == 0 {
        0
    } else {
        BELOW + all - ROW_GAP + more.unwrap_or(0)
    }
}

fn mean(xs: &[i32]) -> Option<i32> {
    let count = i32::try_from(xs.len()).ok().filter(|count| *count > 0)?;
    Some(xs.iter().sum::<i32>() / count)
}

/// The width and the height of a box outside the App.
pub(super) fn size(picture: &LevelPicture, item: &PictureBox, notes: &Notes) -> (i32, i32) {
    let (width, height) = outside_size(picture, item);
    // A whole number: the sizes are far below the limit.
    #[allow(clippy::cast_possible_truncation)]
    let (width, height) = (
        width.ceil() as i32,
        height.ceil() as i32 + note(item, notes),
    );
    // The name of the file is not cut: `package in composer.json`.
    let words = notes.get(&item.part);
    let words = words.filter(|words| item.outside || words.contains('\n'));
    let lines = words.iter().flat_map(|words| words.split('\n'));
    let widths = lines.map(|line| text_width(line, NOTE_LETTERS) + NOTE_SIDES);
    let words = widths.max().unwrap_or(0);
    (on_grid(width.max(words)), height)
}

/// The top of the first row below a frame, and of the row after another one.
pub(super) fn top(frame: &Rect) -> i32 {
    frame.bottom() + BELOW
}

pub(super) fn next_row(y: i32, height: i32) -> i32 {
    on_grid(y + height) + ROW_GAP
}

/// A database with most of its lines from the boxes at the right of an open
/// folder stands at the right end of its row: these lines do not pass through
/// the folder (33i). One box alone keeps its place, near all the boxes that ask it.
pub(super) fn stores_last<'a>(
    boxes: &[&'a PictureBox],
    middles: &mut BTreeMap<&'a StableName, Vec<i32>>,
    end: i32,
) {
    if boxes.len() < 2 {
        return;
    }
    let last = middles.values().flatten().copied().max();
    for item in boxes.iter().filter(|item| item.band == Band::Store) {
        let xs = middles.get_mut(&item.part).filter(|_| !item.outside);
        if let (Some(xs), Some(last)) = (xs, last)
            && 2 * xs.iter().filter(|x| **x > end).count() > xs.len()
        {
            *xs = vec![last + 1];
        }
    }
}

/// Places the boxes that are in no frame. `middles` are the x of the boxes
/// that each one has a line with; the nearest row goes first.
pub(super) fn place<'a>(
    picture: &LevelPicture,
    boxes: &[&'a PictureBox],
    middles: &BTreeMap<&StableName, Vec<i32>>,
    frame: &Rect,
    notes: &Notes,
) -> Vec<(&'a PictureBox, Rect)> {
    let mut list: Vec<(bool, i32, &PictureBox)> = boxes
        .iter()
        .map(|item| {
            let xs = middles.get(&item.part).map_or(&[][..], Vec::as_slice);
            // A box with no line is last: the others are near their users.
            (item.band.is_outside(), mean(xs).unwrap_or(i32::MAX), *item)
        })
        .collect();
    list.sort_by(|a, b| (a.0, a.1, &a.2.part).cmp(&(b.0, b.1, &b.2.part)));
    let list = list.into_iter().map(|(small, middle, item)| {
        let (width, height) = size(picture, item, notes);
        (small, middle, width, height, item)
    });
    // Below an open folder with its sides, there is room for one row (33i).
    let is_one = picture
        .request
        .as_ref()
        .is_some_and(|own| own.inside.is_some() || own.repository.is_some());
    let rows = in_rows(list.collect(), frame.width, |item| {
        (item.0 && !is_one, item.2)
    });
    let mut placed = Vec::new();
    let mut y = top(frame);
    for mut row in rows {
        // A store beside the services is near the box that asks it too.
        row.sort_by_key(|item| item.1);
        let width: i32 = row.iter().map(|item| item.2 + GAP).sum::<i32>() - GAP;
        // The other Apps are at the side where the rest stays nearer to the
        // boxes that use it (D1085).
        let alone = row.iter().filter(|item| item.1 == i32::MAX).count();
        if row.iter().any(|item| item.4.band == Band::Beside) {
            let away = |row: &[(bool, i32, i32, i32, &PictureBox)]| -> i32 {
                let mut x = frame.x + (frame.width - width) / 2;
                let each = row.iter().map(|item| {
                    let middle = x + item.2 / 2;
                    x += item.2 + GAP;
                    if item.1 == i32::MAX {
                        0
                    } else {
                        (middle - item.1).abs()
                    }
                });
                each.sum()
            };
            let mut other = row.clone();
            other.rotate_right(alone);
            if away(&other) < away(&row) {
                row = other;
            }
        }
        let used: Vec<i32> = row
            .iter()
            .map(|item| item.1)
            .filter(|x| *x < i32::MAX)
            .collect();
        let middle = mean(&used).unwrap_or(frame.x + frame.width / 2);
        // Under the boxes that use them, and never outside the frame.
        let left = (middle - width / 2).min(frame.right() - width).max(frame.x);
        let mut x = left.div_euclid(GRID) * GRID;
        let mut height = 0;
        for (_, _, width, tall, item) in row {
            placed.push((
                item,
                Rect {
                    x,
                    y,
                    width,
                    height: tall,
                },
            ));
            x += width + GAP;
            height = height.max(tall);
        }
        y = next_row(y, height);
    }
    placed
}
