//! The places around `src/`: the quiet boxes at the right, and the stores
//! and the services below.

use std::collections::BTreeMap;

use ikarita_model::StableName;

use super::FlowPicture;
use super::layout::{Layout, MARGIN, PAD, TEXT, TOP};
use crate::levels::{Band, LevelPicture, PictureBox};
use crate::places::{Block, QUIET_HEIGHT, outside_size, quiet_width};
use crate::request::{Rect, on_grid, text_width};

const BELOW: i32 = 52;
/// The least width of a row of boxes below.
const ROOM: i32 = 744;

impl<'a> Layout<'a> {
    pub(super) fn quiet(&mut self, picture: &'a LevelPicture, bottom: &mut i32) {
        if picture.quiet.is_empty() {
            return;
        }
        // The words `for ...` are never cut (D834).
        let widths = picture.quiet.iter().map(|folder| {
            let own = quiet_width(&folder.name, Some(&folder.text));
            let words = folder.text.starts_with("for ");
            if words {
                own.max(text_width(&folder.text, TEXT) + 48)
            } else {
                own
            }
        });
        let width = on_grid(widths.max().unwrap_or(0));
        let old = *bottom - TOP;
        let frame = self.frame;
        let block = Block::best(picture.quiet.len(), width, f64::from(old), |more, least| {
            (
                f64::from(frame.right() + more + MARGIN),
                f64::from(TOP + old.max(least) + 150),
            )
        });
        for (number, folder) in picture.quiet.iter().enumerate() {
            let (x, y) = block.at(number);
            // In line with the top of `src/`.
            let rect = Rect {
                x: frame.right() + x,
                y: TOP + y - PAD,
                width,
                height: QUIET_HEIGHT,
            };
            *bottom = (*bottom).max(rect.bottom() + PAD);
            self.quiet.push((folder, rect));
        }
        self.frame.width = on_grid(self.frame.width + block.width - PAD);
    }

    /// The boxes below: the stores at the left, then the services in the
    /// order of the boxes that call them, then the others.
    pub(super) fn outside(&mut self, picture: &'a LevelPicture, flow: &FlowPicture, all: bool) {
        let mut wanted: BTreeMap<&StableName, i32> = BTreeMap::new();
        for (line, look) in picture.lines.iter().zip(&flow.lines) {
            if look.quiet {
                continue;
            }
            if let Some(from) = self.boxes.iter().find(|own| own.item.part == line.from) {
                let x = if from.is_last {
                    from.rect.x + from.rect.width / 2
                } else {
                    self.columns[from.column].lane
                };
                wanted.insert(&line.to, x);
            }
        }
        let mut list: Vec<(u8, i32, &PictureBox, i32, i32)> = picture
            .boxes
            .iter()
            .filter(|item| item.band != Band::Code && (all || !item.removed))
            .map(|item| {
                let (width, height) = outside_size(picture, item);
                // A whole number: the sizes are far below the limit.
                #[allow(clippy::cast_possible_truncation)]
                let (width, height) = (on_grid(width.ceil() as i32), height.ceil() as i32);
                // A service has no line of facts: its words need one.
                let has_line = item.outside && flow.notes.contains_key(&item.part);
                let height = height + if has_line { 14 } else { 0 };
                let x = wanted.get(&item.part).copied();
                let group = if item.band == Band::Store {
                    0
                } else if x.is_some() {
                    1
                } else {
                    2
                };
                (group, x.unwrap_or(0), item, width, height)
            })
            .collect();
        list.sort_by_key(|(group, x, item, ..)| (*group, *x, &item.part));
        // A narrow App has room for some boxes in one row too.
        let mut left = self.source.x;
        let mut right = self.frame.right().max(left + ROOM);
        // One row is easier to read than two: a line to a second row crosses
        // the words of the first. The row can be a quarter wider than the App.
        let all: i32 = list.iter().map(|(.., width, _)| width + MARGIN).sum();
        if all - MARGIN <= (self.frame.right() - left) * 5 / 4 {
            // The place under the word `request` is free.
            let more = left + all - MARGIN - right;
            left -= more.clamp(0, left - MARGIN);
            right = right.max(left + all - MARGIN);
        }
        let mut rows: Vec<Vec<(i32, &PictureBox, i32, i32)>> = vec![Vec::new()];
        let mut used = 0;
        for (_, x, item, width, height) in list {
            if used + width > right - left && used > 0 {
                rows.push(Vec::new());
                used = 0;
            }
            used += width + MARGIN;
            if let Some(row) = rows.last_mut() {
                row.push((x, item, width, height));
            }
        }
        let mut y = self.frame.bottom() + BELOW;
        for (number, row) in rows.into_iter().enumerate() {
            let mut rest: i32 = row.iter().map(|(_, _, width, _)| width + MARGIN).sum();
            let mut next = left;
            let mut low = y;
            for (x, item, width, height) in row {
                // Under the box that calls it, with room for the others.
                let most = right + MARGIN - rest;
                let own = if x > 0 {
                    (x - width / 2).min(most).max(next)
                } else {
                    next
                };
                self.outside.push((
                    item,
                    Rect {
                        x: own,
                        y,
                        width,
                        height,
                    },
                    number,
                ));
                next = own + width + MARGIN;
                rest -= width + MARGIN;
                low = low.max(y + height);
            }
            y = low + BELOW - MARGIN;
        }
    }
}
