//! The columns of the picture with each file of a full folder (33i): the rows
//! of the short picture keep their places, and the others come below them and
//! in more columns.

use ikarita_model::StableName;

use super::layout::{Column, PAD, width_of};
use crate::request::Item;
use crate::request::layout::{Group, HEAD, PlacedRow};
use crate::request::shapes::{GRID, Rect};

/// The most columns: with more of them, the rows are far from their lines.
pub(in crate::request) const COLUMNS: usize = 8;
/// The space between two columns: the lines of the rows pass there.
const BETWEEN: i32 = 36;
/// The row `+N more`.
const MORE: i32 = 24;

/// Where each column ends in the list of the items. The removed ones are the
/// last of the list and of the last column, so no other row moves for them.
fn ends(tall: &[i32], first: usize, removed: usize, columns: usize) -> Vec<usize> {
    let now = tall.len() - removed;
    let sum = |own: &[i32]| own.iter().sum::<i32>();
    let fill = |high: i32| {
        let mut found = vec![first];
        let mut used = sum(&tall[..first]);
        for (at, own) in tall.iter().enumerate().take(now).skip(first) {
            if used + own > high {
                found.push(at);
                used = 0;
            }
            used += own;
            if let Some(end) = found.last_mut() {
                *end = at + 1;
            }
        }
        found
    };
    // The lowest height that has room for all of them.
    let all = sum(&tall[..now]);
    let least = tall.iter().copied().max().unwrap_or(0);
    let mut high = sum(&tall[..first])
        .max(all / i32::try_from(columns).unwrap_or(1))
        .max(least);
    let mut found = fill(high);
    while found.len() > columns {
        high += GRID;
        found = fill(high);
    }
    if let Some(end) = found.last_mut() {
        *end = tall.len();
    }
    found
}

impl<'a> Column<'a> {
    pub(super) fn more(
        &mut self,
        holder: &'a StableName,
        name: String,
        x: i32,
        y: i32,
        width: i32,
    ) -> i32 {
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

    /// The frame of many jobs: a quiet one, for it is no folder.
    pub(super) fn group(&mut self, item: &'a Item, x: i32, y: i32, width: i32) -> i32 {
        let mut next = self.place(&item.items, x + PAD, y + HEAD, width - 2 * PAD);
        if let Some(open) = self.open.filter(|_| item.more.count > 0) {
            next = self.more(open, item.more.text(), x + PAD, next, width - 2 * PAD);
        }
        let words = [Some(item.name.as_str()), item.text.as_deref()];
        let words: Vec<&str> = words.into_iter().flatten().collect();
        self.layout.groups.push(Group {
            end: item.part.clone(),
            text: words.join(" · "),
            rect: Rect {
                x,
                y,
                width,
                height: next + GRID - y,
            },
        });
        next + GRID
    }

    /// Places the items in so many columns, from `x` and `y`; gives the width
    /// of all of them and the y below the last row.
    pub(super) fn in_columns(
        &mut self,
        items: &'a [Item],
        first: usize,
        columns: usize,
        (x, y): (i32, i32),
    ) -> (i32, i32) {
        let tall = self.heights(items);
        let removed = items.iter().rev().take_while(|item| item.removed).count();
        let first = first.min(items.len() - removed);
        let (mut left, mut bottom, mut start) = (x, y, 0);
        for end in ends(&tall, first, removed, columns) {
            if start > 0 {
                left += BETWEEN;
            }
            let own = &items[start..end];
            // A long description gives no width here: the card has all of it.
            let width = width_of(own, false);
            bottom = bottom.max(self.place(own, left, y, width));
            left += width;
            start = end;
        }
        (left - x, bottom)
    }
}
