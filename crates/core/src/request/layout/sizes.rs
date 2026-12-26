//! What an item needs: its width, and the order of the boxes in a frame.

use ikarita_model::Station;

use super::{
    GRID, INNER_GAP, LANE_LEFT, LANE_RIGHT, LARGE_WIDTH, NAME, NAME_CHARS, PAD, ROW, TEXT, on_grid,
    text_width,
};
use super::{Item, Look};
use crate::request::all_items;

pub(super) fn small_name(name: &str) -> i32 {
    text_width(name, 78).min(NAME_CHARS * 78 / 10)
}

/// The least width of an item.
pub(super) fn need(item: &Item) -> i32 {
    let width = match item.look {
        Look::Large => {
            // The facts have two lines.
            let facts = item.text.as_deref().map_or(0, |t| text_width(t, TEXT));
            LARGE_WIDTH
                .max(text_width(&item.name, NAME) + 36)
                .max(facts / 2 + 60)
        }
        Look::Small => {
            let text = item.text.as_deref().map_or(0, |t| text_width(t, TEXT) + 16);
            small_name(&item.name) + 44 + text + item.indent()
        }
        Look::Frame => {
            let rows = item.rows.iter().map(|row| {
                let note = row.note.as_deref().map_or(0, |n| text_width(n, TEXT) + 16);
                text_width(&row.name, ROW) + 30 + note
            });
            let inside = needs(&item.items).max(rows.max().unwrap_or(0));
            (inside + 2 * PAD + lane(item)).max(text_width(&item.name, NAME) + 172)
        }
    };
    on_grid(width)
}

/// The room at the left of the rows for the lines that pass a row.
pub(super) fn lane(item: &Item) -> i32 {
    let opened = item.opened.as_ref();
    opened.map_or(0, |own| len(own.beside(&item.items)) * GRID)
}

/// The room at the right of the App for the lines from such rows to their
/// services.
pub(super) fn lanes(items: &[Item]) -> i32 {
    let all = all_items(items).into_iter();
    let opened = all.filter(|item| item.opened.is_some());
    let rows = opened.flat_map(|item| &item.items);
    let calls = rows.filter(|row| row.calls).count();
    len(calls.saturating_sub(1)) * GRID
}

/// The boxes of a frame: the large ones above the small ones, the small
/// ones, and the large ones below.
///
/// A frame that holds the code that answers and the pages has the pages and
/// the files for the browser in a second column at the right (33f): a
/// request goes from the left to the right.
pub(super) struct Split<'a> {
    pub above: Vec<&'a Item>,
    pub small: Vec<&'a Item>,
    pub below: Vec<&'a Item>,
    pub right: Vec<&'a Item>,
}

/// True for the items of a frame that holds the code that answers and the
/// pages.
pub(in crate::request) fn has_two_columns(items: &[Item]) -> bool {
    let has = |own: Station| {
        let mut big = items.iter().filter(|item| item.is_big());
        big.any(|item| item.stations.first() == Some(&own))
    };
    let mut big = items.iter().filter(|item| item.is_big());
    let has_whole = items.iter().any(|item| item.whole);
    (has(Station::Answer) && has(Station::Page)) || (has_whole && big.any(|item| !is_way(item)))
}

/// True for the folder that is its own routes, and for the code before it.
pub(super) fn is_way(item: &Item) -> bool {
    item.whole || item.stations.first() == Some(&Station::WayIn)
}

/// The order beside such a folder: the open one of the helpers, the data, the code that it calls, the
/// pieces of the pages.
pub(super) fn beside(item: &Item) -> (bool, bool, Option<Station>) {
    let station = item.stations.first().copied();
    let is_data = station == Some(Station::Data);
    (item.opened.is_none(), !is_data, station)
}

pub(super) fn split(items: &[Item]) -> Split<'_> {
    let (mut big, small): (Vec<&Item>, Vec<&Item>) = items.iter().partition(|item| item.is_big());
    big.sort_by_key(|item| item.stations.first().copied());
    if items.iter().any(|item| item.whole) {
        let (above, mut right): (Vec<&Item>, Vec<&Item>) =
            big.into_iter().partition(|item| is_way(item));
        right.sort_by_key(|item| beside(item));
        return Split {
            above,
            small,
            below: Vec::new(),
            right,
        };
    }
    let station = |item: &Item| item.stations.first().copied();
    let right = if has_two_columns(items) {
        let at = big.partition_point(|item| station(item) < Some(Station::Page));
        big.split_off(at)
    } else {
        Vec::new()
    };
    let first = big.first().and_then(|item| item.stations.first().copied());
    let cut = big
        .iter()
        .position(|item| {
            let station = item.stations.first().copied();
            station > Some(Station::Answer) && station != first
        })
        .unwrap_or(big.len());
    let below = big.split_off(cut);
    Split {
        above: big,
        small,
        below,
        right,
    }
}

impl Split<'_> {
    /// The width of the second column with the space before it.
    pub(super) fn right_width(&self) -> i32 {
        let widths = self.right.iter().map(|item| need(item));
        widths.max().map_or(0, |width| width + INNER_GAP)
    }

    /// The small boxes are in two columns: each one touches a free lane.
    /// The folders of templates have one, with their numbers in a line.
    pub(super) fn columns(&self) -> i32 {
        let one = self.small.len() < 2
            || self.small.iter().any(|item| item.leaf.is_some())
            || self.small.iter().any(|item| item.text.is_some());
        if one { 1 } else { 2 }
    }

    /// The room for the lines beside the small boxes.
    pub(super) fn lanes(&self) -> (i32, i32) {
        if self.above.is_empty() || self.below.is_empty() || self.small.is_empty() {
            (0, 0)
        } else {
            (LANE_LEFT, LANE_RIGHT)
        }
    }

    pub(super) fn small_rows(&self) -> i32 {
        rows(self.small.len(), self.columns())
    }
}

pub(in crate::request) fn len(count: usize) -> i32 {
    i32::try_from(count).unwrap_or(i32::MAX / 1000)
}

/// The rows of a number of boxes in columns.
pub(super) fn rows(count: usize, columns: i32) -> i32 {
    (len(count) + columns - 1) / columns
}

pub(super) fn needs(items: &[Item]) -> i32 {
    let split = split(items);
    let big = split
        .above
        .iter()
        .chain(&split.below)
        .map(|item| need(item));
    let (left, right) = split.lanes();
    let columns = split.columns();
    let one = split.small.iter().map(|item| need(item)).max().unwrap_or(0);
    let small = if split.small.is_empty() {
        0
    } else {
        left + right + columns * one + (columns - 1) * GRID
    };
    big.max().unwrap_or(0).max(small) + split.right_width()
}
