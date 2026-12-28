//! The routes of the lines from the rows of the open folder of the helpers: from one row down to the next, and around the small boxes at the side.

use ikarita_model::StableName;

use crate::request::Look;
use crate::request::drawing::Drawing;
use crate::request::shapes::{GRID, Rect, on_grid};

impl<'a> Drawing<'a> {
    /// The small boxes at the side of the App, in a picture with the open
    /// folder of the helpers: its lines pass around them.
    pub(in crate::request) fn aside(&self) -> Option<Rect> {
        let mut rows = self.layout.boxes.iter();
        rows.find(|placed| placed.item.opened.is_some())?;
        let top = self.request.items.iter().filter(|item| !item.is_big());
        let top: Vec<&StableName> = top.map(|item| &item.part).collect();
        let boxes = self.layout.boxes.iter();
        let parts = boxes.filter(|placed| top.contains(&&placed.item.part));
        let quiet = self.layout.quiet.iter().map(|(_, rect)| *rect);
        parts.map(|placed| placed.rect).chain(quiet).reduce(|a, b| {
            let (x, y) = (a.x.min(b.x), a.y.min(b.y));
            Rect {
                x,
                y,
                width: a.right().max(b.right()) - x,
                height: a.bottom().max(b.bottom()) - y,
            }
        })
    }

    /// The rows of the open folder of the helpers.
    pub(in crate::request) fn rows(&self) -> Vec<&'a StableName> {
        let boxes = self.layout.boxes.iter();
        if self.request.inside.is_some() || self.request.repository.is_some() {
            let rows = boxes.filter(|placed| placed.item.look == Look::Small);
            return rows.map(|placed| &placed.item.part).collect();
        }
        let opened = boxes.filter(|placed| placed.item.opened.is_some());
        opened
            .flat_map(|placed| &placed.item.items)
            .map(|item| &item.part)
            .collect()
    }

    /// A route starts and ends at the border of a row, not at the line of the
    /// grid inside it.
    pub(in crate::request) fn to_borders(
        &self,
        mut route: Vec<(i32, i32)>,
        from: &StableName,
        to: &StableName,
    ) -> Vec<(i32, i32)> {
        let rows = self.rows();
        let last = route.len().saturating_sub(1);
        for (name, at, near) in [(from, 0, 1), (to, last, last.saturating_sub(1))] {
            let mut boxes = self.layout.boxes.iter();
            let row = boxes.find(|placed| &placed.item.part == name && rows.contains(&name));
            let Some(row) = row.filter(|_| last > 0) else {
                continue;
            };
            if route[at].0 == route[near].0 {
                route[at].1 = match route[at].1 < route[near].1 {
                    true => row.rect.bottom(),
                    false => row.rect.y,
                };
            }
        }
        route
    }
}

/// A row with its top and its bottom on lines of the grid, so that a line can
/// go from one row down to the next.
pub(in crate::request) fn on_lines(row: &Rect) -> Rect {
    let y = on_grid(row.y);
    Rect {
        y,
        height: row.bottom() / GRID * GRID - y,
        ..*row
    }
}
