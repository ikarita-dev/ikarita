//! The two ends of each line of a drawing: a box, a row, a frame, or the
//! libraries of a folder.

use std::collections::BTreeMap;

use ikarita_model::StableName;

use super::Drawing;
use crate::levels::{Band, LevelPicture, PictureBox};
use crate::request::layout::Layout;
use crate::request::router::End;
use crate::request::{Look, Request, repository, work};

impl<'a> Drawing<'a> {
    /// The boxes in no frame, and for each one the middles of the boxes at
    /// the other ends of its lines.
    pub(super) fn ends_of(
        picture: &'a LevelPicture,
        request: &Request,
        layout: &Layout,
        all: bool,
    ) -> (Vec<&'a PictureBox>, BTreeMap<&'a StableName, Vec<i32>>) {
        let known = |name: &StableName| {
            let mut boxes = layout.boxes.iter();
            boxes.find(|placed| &placed.item.part == name)
        };
        let mut middles: BTreeMap<&StableName, Vec<i32>> = BTreeMap::new();
        for (line, look) in picture.lines.iter().zip(&request.lines) {
            if look.quiet || (line.removed && !all) {
                continue;
            }
            for (end, other) in [(&line.from, &line.to), (&line.to, &line.from)] {
                if let (None, Some(other)) = (known(end), known(other)) {
                    let middle = other.rect.x + other.rect.width / 2;
                    middles.entry(end).or_default().push(middle);
                }
            }
        }
        let boxes: Vec<&PictureBox> = picture
            .boxes
            .iter()
            .filter(|item| (all || !item.removed) && known(&item.part).is_none())
            .filter(|item| item.band != Band::Code)
            .collect();
        (boxes, middles)
    }

    /// Each box that a line can start or end at.
    pub(super) fn ends(&self) -> BTreeMap<&StableName, End> {
        let rows = self.rows();
        let inside = self.layout.boxes.iter().map(|placed| {
            let is_row = rows.contains(&&placed.item.part);
            (
                &placed.item.part,
                if is_row {
                    work::on_lines(&placed.rect)
                } else {
                    placed.rect
                },
                placed.item.look == Look::Frame,
            )
        });
        let outside = self
            .outside
            .iter()
            .map(|(item, rect)| (&item.part, *rect, false));
        // The App itself, for a box that no part of it uses (D1085).
        let app = self.picture.open.iter();
        let app = app.map(|app| (app, self.layout.frame, true));
        inside
            .chain(outside)
            .chain(app)
            .enumerate()
            .map(|(number, (name, rect, frame))| {
                (
                    name,
                    End {
                        rect,
                        number,
                        frame,
                    },
                )
            })
            .collect()
    }

    /// The end of a line: the libraries of a folder, and not its frame (33j).
    pub(super) fn end_of(&self, to: &StableName, ends: &BTreeMap<&StableName, End>) -> Option<End> {
        let end = *ends.get(to)?;
        let column = self.request.repository.as_ref();
        let column = column.and_then(|_| repository::column(&self.layout, to));
        Some(column.map_or(end, |rect| End {
            rect,
            frame: false,
            ..end
        }))
    }
}
