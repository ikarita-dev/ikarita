//! The services of the rows stand below the open folder of the helpers, in the order of the rows; each other box outside the App is at their left.

use std::collections::BTreeMap;

use ikarita_model::StableName;

use crate::levels::{LevelPicture, PictureBox};
use crate::request::layout::{Layout, len};
use crate::request::outside::{self, GAP, Notes};
use crate::request::shapes::{GRID, Rect};

/// About the height of two rows of services: with no more, they stay below
/// the folder.
const TWO_ROWS: i32 = 250;
/// How far the border between the two parts moves in one step.
const MOVE: i32 = 5 * GRID;

/// The two parts of the room below a frame with such a folder.
pub(in crate::request) struct Below {
    /// The left side of the folder.
    x: i32,
    /// The services of the rows, the ones of the first row first.
    services: Vec<StableName>,
}

impl Below {
    /// `None` for a picture with no such folder, or with no line from it.
    pub(in crate::request) fn of(
        layout: &Layout,
        lines: &[(&StableName, &StableName)],
        boxes: &[PictureBox],
    ) -> Option<Self> {
        let mut placed = layout.boxes.iter();
        let folder = placed.find(|placed| placed.item.opened.is_some())?;
        let is_service = |name: &StableName| {
            let mut boxes = boxes.iter();
            boxes.any(|item| item.outside && item.part == *name)
        };
        let mut services: Vec<StableName> = Vec::new();
        for row in &folder.item.items {
            for (_, to) in lines.iter().filter(|(from, _)| **from == row.part) {
                if is_service(to) && !services.contains(to) {
                    services.push((*to).clone());
                }
            }
        }
        (!services.is_empty()).then_some(Below {
            x: folder.rect.x,
            services,
        })
    }

    fn has(&self, item: &PictureBox) -> bool {
        self.services.contains(&item.part)
    }

    /// The left and the right part of the room below a frame, and about the
    /// height of their boxes. The right one starts at the folder, or more to
    /// the left when this makes the picture less high.
    fn parts(&self, boxes: &[PictureBox], frame: &Rect, notes: &Notes) -> (Rect, Rect, i32) {
        let (services, others): (Vec<PictureBox>, Vec<PictureBox>) =
            boxes.iter().cloned().partition(|item| self.has(item));
        let at = |x: i32| {
            let left = Rect {
                width: x - GAP - frame.x,
                ..*frame
            };
            let right = Rect {
                x,
                width: frame.right() - x,
                ..*frame
            };
            let height = outside::height(&services, right.width, notes)
                .max(outside::height(&others, left.width, notes));
            (left, right, height)
        };
        let mut best = at(self.x);
        let mut x = self.x - MOVE;
        let is_high = best.2 > TWO_ROWS;
        while is_high && x > frame.x + MOVE {
            let next = at(x);
            if next.2 < best.2 {
                best = next;
            }
            x -= MOVE;
        }
        best
    }

    /// Places the boxes of the two parts.
    pub(in crate::request) fn place<'a>(
        &self,
        picture: &LevelPicture,
        boxes: &[&'a PictureBox],
        middles: &BTreeMap<&StableName, Vec<i32>>,
        frame: &Rect,
        notes: &Notes,
    ) -> Vec<(&'a PictureBox, Rect)> {
        let all: Vec<PictureBox> = boxes.iter().map(|item| (*item).clone()).collect();
        let (left, right, _) = self.parts(&all, frame, notes);
        let (services, others): (Vec<&PictureBox>, Vec<&PictureBox>) =
            boxes.iter().partition(|item| self.has(item));
        let mut placed = outside::place(picture, &others, middles, &left, notes);
        spread(&mut placed, left.x);
        // The lines leave the rows at the right: the first row has the lane
        // that is the most right, so its service is there too.
        let mut rows: Vec<Vec<(&'a PictureBox, (i32, i32))>> = Vec::new();
        let mut used = 0;
        for name in &self.services {
            let Some(item) = services.iter().find(|item| item.part == *name) else {
                continue;
            };
            let size = outside::size(picture, item, notes);
            match rows.last_mut() {
                Some(row) if used + GAP + size.0 <= right.width => {
                    used += GAP + size.0;
                    row.push((item, size));
                }
                _ => {
                    used = size.0;
                    rows.push(vec![(item, size)]);
                }
            }
        }
        let mut y = outside::top(&right);
        for row in rows {
            let mut x = right.right();
            let mut tall = 0;
            for (item, (width, height)) in row {
                x -= width;
                placed.push((
                    item,
                    Rect {
                        x: x.div_euclid(GRID) * GRID,
                        y,
                        width,
                        height,
                    },
                ));
                x -= GAP;
                tall = tall.max(height);
            }
            y = outside::next_row(y, tall);
        }
        placed
    }
}

/// The most room more between two boxes of the left part.
const MORE: i32 = 132;

/// Uses the free room at the left for the words of the lines between the
/// boxes and above them. The last box of a row stays.
fn spread(placed: &mut [(&PictureBox, Rect)], left: i32) {
    for row in placed.chunk_by_mut(|a, b| a.1.y == b.1.y) {
        let count = len(row.len()) - 1;
        if count == 0 {
            continue;
        }
        let room = (row[0].1.x - left) / count;
        let more = room.clamp(0, MORE) / GRID * GRID;
        for (after, (_, rect)) in (0..).zip(row.iter_mut().rev()) {
            rect.x -= after * more;
        }
    }
}

/// About the height of the boxes below a frame.
pub(in crate::request) fn height(
    below: Option<&Below>,
    boxes: &[PictureBox],
    frame: &Rect,
    notes: &Notes,
) -> i32 {
    let Some(below) = below else {
        return outside::height(boxes, frame.width, notes);
    };
    below.parts(boxes, frame, notes).2
}
