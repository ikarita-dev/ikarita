//! The services of the rows stand below the open folder of the helpers, in the order of the rows; each other box outside the App is at their left.

use std::collections::BTreeMap;

use ikarita_model::StableName;

use crate::levels::{LevelPicture, PictureBox};
use crate::request::layout::{Layout, len};
use crate::request::outside::{self, GAP, Notes};
use crate::request::shapes::{GRID, Rect};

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

    /// The left and the right part of the room below a frame.
    fn parts(&self, frame: &Rect) -> (Rect, Rect) {
        let left = Rect {
            width: self.x - GAP - frame.x,
            ..*frame
        };
        let right = Rect {
            x: self.x,
            width: frame.right() - self.x,
            ..*frame
        };
        (left, right)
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
        let (left, right) = self.parts(frame);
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
    let (left, right) = below.parts(frame);
    let (services, others): (Vec<PictureBox>, Vec<PictureBox>) =
        boxes.iter().cloned().partition(|item| below.has(item));
    let services = outside::height(&services, right.width, notes);
    outside::height(&others, left.width, notes).max(services)
}
