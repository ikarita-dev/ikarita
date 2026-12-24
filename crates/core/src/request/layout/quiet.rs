//! The place of the quiet boxes in the picture of a request (33a, D759).

use super::sizes::{len, rows};
use super::{GRID, Item, Layout, PAD, Placed, Rect, on_grid};
use crate::places::{Block, QUIET_HEIGHT, QUIET_STEP, fit, quiet_width};
use crate::tree::TopFolder;

impl<'a> Layout<'a> {
    /// Places the quiet boxes at the right in the frame, where no line
    /// passes (33a, D759): the top folders with no part, and the parts at the
    /// top that are no station, together in the order of the list. `size`
    /// gives the size of the picture for a size of the frame.
    pub(in crate::request) fn quiet(
        &mut self,
        items: &'a [Item],
        folders: &'a [TopFolder],
        size: impl Fn(i32, i32) -> (f64, f64),
    ) {
        let mut all: Vec<(bool, bool, &str, Result<&'a Item, &'a TopFolder>)> = items
            .iter()
            .filter(|item| !item.is_big())
            .map(|item| {
                let is_file = !item.name.ends_with('/');
                (item.removed, is_file, item.name.as_str(), Ok(item))
            })
            .chain(
                folders
                    .iter()
                    .map(|f| (false, false, f.name.as_str(), Err(f))),
            )
            .collect();
        if all.is_empty() {
            return;
        }
        all.sort_by_key(|(removed, is_file, name, _)| (*removed, *is_file, *name));
        let widths = all.iter().map(|(.., name, one)| {
            let text = match one {
                Ok(item) => item.text.as_deref(),
                Err(folder) => Some(folder.text.as_str()),
            };
            quiet_width(name, text)
        });
        let width = on_grid(widths.max().unwrap_or(0));
        let frame = self.frame;
        let right = Block::best(all.len(), width, f64::from(frame.height), |more, least| {
            size(frame.width + more, frame.height.max(least))
        });
        let mut best = (
            fit(size(
                frame.width + right.width,
                frame.height.max(right.height),
            )),
            frame.width + right.width,
            right.height,
        );
        let mut places: Vec<Rect> = (0..all.len())
            .map(|number| {
                let (x, y) = right.at(number);
                Rect {
                    x: frame.right() + x,
                    y: frame.y + y,
                    width,
                    height: QUIET_HEIGHT,
                }
            })
            .collect();
        // Below the first or the last column, when that shows the picture
        // larger (D759).
        for &(x, y, room) in self.below.last().into_iter().chain(self.below.first()) {
            let columns = (room + GRID) / (width + GRID);
            let columns = columns.min(len(all.len()));
            if columns == 0 {
                continue;
            }
            let wide = (room + GRID) / columns - GRID;
            let down = rows(all.len(), columns);
            let height = y + down * QUIET_STEP + PAD - frame.y;
            let seen = fit(size(frame.width, frame.height.max(height)));
            if seen > best.0 {
                best = (seen, frame.width, height);
                places = (0..len(all.len()))
                    .map(|at| Rect {
                        x: x + at / down * (wide + GRID),
                        y: y + at % down * QUIET_STEP,
                        width: wide,
                        height: QUIET_HEIGHT,
                    })
                    .collect();
            }
        }
        for ((.., one), rect) in all.into_iter().zip(places) {
            match one {
                Ok(item) => self.boxes.push(Placed { item, rect }),
                Err(folder) => self.quiet.push((folder, rect)),
            }
        }
        self.frame.width = on_grid(best.1);
        self.frame.height = on_grid(frame.height.max(best.2));
    }
}
