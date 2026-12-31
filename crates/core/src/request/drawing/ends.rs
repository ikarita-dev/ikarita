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
        // The same places in each view, also when the lines are others (33j).
        let sides = request.repository.as_ref().map(|own| &own.users);
        for (name, users) in picture.boxes.iter().filter_map(|item| {
            let own = sides?.get(&item.part)?;
            Some((&item.part, own))
        }) {
            let all = repository::MIDDLES.iter().zip(users);
            let all = all.flat_map(|(x, count)| std::iter::repeat_n(*x, *count));
            middles.insert(name, all.collect());
        }
        let lines = picture.lines.iter().zip(&request.lines);
        for (line, look) in lines.filter(|_| sides.is_none()) {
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
        // The frame of the jobs at the left of a folder (33i).
        let groups = self.layout.groups.iter();
        let groups = groups.filter(|_| self.request.inside.is_some());
        let groups = groups.map(|own| (&own.end, own.rect, true));
        inside
            .chain(outside)
            .chain(app)
            .chain(groups)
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

    /// The end of a line: the quiet frame of the libraries or the services
    /// (33j), and not the folder.
    pub(super) fn end_of(
        &self,
        at: usize,
        to: &StableName,
        ends: &BTreeMap<&StableName, End>,
    ) -> Option<End> {
        // Each line has its own way: its words say what this App asks.
        let mut groups = self.layout.groups.iter();
        if let Some(group) = groups.find(|own| own.end == *to) {
            return Some(End {
                rect: group.rect,
                number: ends.len() + at,
                frame: true,
            });
        }
        ends.get(to).copied()
    }
}
