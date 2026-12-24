//! What an item needs: its width, and the order of the boxes in a frame.

use ikarita_model::Station;

use super::{
    GRID, LANE_LEFT, LANE_RIGHT, LARGE_WIDTH, NAME, NAME_CHARS, PAD, ROW, TEXT, on_grid, text_width,
};
use super::{Item, Look};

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
            small_name(&item.name) + 42 + text
        }
        Look::Frame => {
            let rows = item.rows.iter().map(|row| {
                let note = row.note.as_deref().map_or(0, |n| text_width(n, TEXT) + 16);
                text_width(&row.name, ROW) + 30 + note
            });
            let inside = needs(&item.items).max(rows.max().unwrap_or(0));
            (inside + 2 * PAD).max(text_width(&item.name, NAME) + 172)
        }
    };
    on_grid(width)
}

/// The boxes of a frame: the large ones above the small ones, the small
/// ones, and the large ones below.
pub(super) struct Split<'a> {
    pub above: Vec<&'a Item>,
    pub small: Vec<&'a Item>,
    pub below: Vec<&'a Item>,
}

pub(super) fn split(items: &[Item]) -> Split<'_> {
    let (mut big, small): (Vec<&Item>, Vec<&Item>) = items.iter().partition(|item| item.is_big());
    big.sort_by_key(|item| item.stations.first().copied());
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
    }
}

impl Split<'_> {
    /// The small boxes are in two columns: each one touches a free lane.
    /// The folders of templates have one, with their numbers in a line.
    pub(super) fn columns(&self) -> i32 {
        let one = self.small.len() < 2 || self.small.iter().any(|item| item.text.is_some());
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

pub(super) fn len(count: usize) -> i32 {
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
    big.max().unwrap_or(0).max(small)
}
