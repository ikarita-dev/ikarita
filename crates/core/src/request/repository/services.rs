//! The services outside of the first picture (33j). When the lines to them
//! are too many to follow, they are rows in one frame, and each App has one
//! line to it.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Role, StableName};

use super::apps::{Apps, Kind};
use super::lines::{LINES, Pair};
use crate::levels::{LevelLine, PictureBox};
use crate::request::layout::Group;
use crate::request::outside::{self, GAP};
use crate::request::shapes::{GRID, Rect, on_grid, text_width};

/// The name of the end of a joined line. No part has it: the name of a part
/// starts with its kind and `:`.
const NAME: &str = "services outside";
/// The most lines from the Apps to the services that a person can follow.
const LINES_TO_FOLLOW: usize = 6;
const MOST_COLUMNS: i32 = 4;
/// The head of a quiet frame, and the space around its rows.
const HEAD: i32 = 36;
const PAD: i32 = 12;
const ROW: i32 = 30;
const STEP: i32 = 36;
/// The least room for the tables beside the services.
const BESIDE: i32 = 25 * GRID;
/// The letters of the names of the Apps that ask a service.
const NAMES: usize = 22;

/// The rows of the frame of the services, in their order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Services {
    /// `Services outside · 12`.
    pub text: String,
    /// Each service, and who asks it: `web, worker` or `3 use it`.
    pub rows: Vec<(StableName, Option<String>)>,
    /// The width of a row.
    width: i32,
}

pub(super) fn group_name() -> StableName {
    StableName::from_text(NAME)
}

/// The same for the jobs of one kind in the picture of a folder (33i).
pub(crate) fn kind_group(word: &str) -> StableName {
    StableName::from_text(&format!("{word}s outside"))
}

/// True for the end of a joined line that is no part.
pub(crate) fn is_group(name: &StableName) -> bool {
    !name.as_str().contains(':') && name.as_str().ends_with(" outside")
}

impl Apps<'_> {
    pub(super) fn is_service(&self, name: &StableName) -> bool {
        let part = self.parts.get(name);
        part.is_some_and(|part| part.role == Role::Outside)
    }

    fn calls(&self) -> impl Iterator<Item = &LevelLine> {
        let lines = self.first.lines.iter();
        lines.filter(|line| self.is_app(&line.from) && self.is_service(&line.to))
    }

    /// The same answer for each view: a removed line does not count.
    pub(super) fn has_many_calls(&self) -> bool {
        self.calls().filter(|line| !line.removed).count() > LINES_TO_FOLLOW
    }

    pub(super) fn services(&self) -> Option<Services> {
        if !self.has_many_calls() {
            return None;
        }
        let mut users: BTreeMap<&StableName, Vec<&str>> = BTreeMap::new();
        for item in &self.first.boxes {
            if self.is_service(&item.part) {
                users.insert(&item.part, Vec::new());
            }
        }
        for line in self.calls().filter(|line| !line.removed) {
            let label = self.parts.get(&line.from).map_or("", |own| &own.label);
            let label = label.rsplit('/').next().unwrap_or(label);
            users.entry(&line.to).or_default().push(label);
        }
        let mut all: Vec<_> = users.into_iter().collect();
        all.sort_by_key(|(name, users)| (Reverse(users.len()), *name));
        let mut width = 0;
        let rows = all.into_iter().map(|(name, users)| {
            let names = users.join(", ");
            let text = match users.len() {
                0 => None,
                1 | 2 if names.chars().count() <= NAMES => Some(names),
                1 => Some("1 uses it".to_owned()),
                many => Some(format!("{many} use it")),
            };
            let part = self.parts.get(name);
            let own = part.map_or(0, |own| {
                text_width(&own.word, 66) + text_width(&own.label, 76)
            });
            let end = text.as_deref().map_or(0, |text| text_width(text, 68));
            width = width.max(on_grid(own + end + 72));
            (name.clone(), text)
        });
        let rows: Vec<_> = rows.collect();
        let gone = |name: &StableName| {
            let mut boxes = self.first.boxes.iter();
            boxes.any(|item| item.part == *name && item.removed)
        };
        let count = rows.iter().filter(|(name, _)| !gone(name)).count();
        Some(Services {
            text: format!("Services outside · {count}"),
            rows,
            width,
        })
    }

    /// The ends of the joined line that a line to a service is in: the App, or
    /// its folder when it has no box or is one of many libraries.
    pub(super) fn calls_by_end(
        &self,
        is_drawn: impl Fn(&StableName) -> bool,
    ) -> BTreeMap<Pair, Vec<&LevelLine>> {
        let mut libraries: BTreeMap<StableName, BTreeSet<&StableName>> = BTreeMap::new();
        for line in self.calls().filter(|own| self.is(&own.from, Kind::Library)) {
            if let Some(folder) = self.frame(&line.from) {
                libraries.entry(folder).or_default().insert(&line.from);
            }
        }
        let mut found: BTreeMap<Pair, Vec<&LevelLine>> = BTreeMap::new();
        for line in self.calls() {
            let is_library = self.is(&line.from, Kind::Library);
            let folder = self.frame(&line.from).filter(|folder| {
                !is_drawn(&line.from) || (is_library && libraries[folder].len() > LINES)
            });
            let end = folder.unwrap_or_else(|| line.from.clone());
            let pair = (end, group_name());
            found.entry(pair).or_default().push(line);
        }
        found
    }

    /// `calls 9 of 12`.
    pub(super) fn calls_text(&self, now: &[&LevelLine]) -> String {
        let called: BTreeSet<&StableName> = now.iter().map(|line| &line.to).collect();
        let boxes = self.first.boxes.iter().filter(|item| !item.removed);
        let all = boxes.filter(|item| self.is_service(&item.part)).count();
        format!("calls {} of {all}", called.len())
    }
}

type Boxes<'a> = Vec<(&'a PictureBox, Rect)>;

impl Services {
    pub(in crate::request) fn has(&self, name: &StableName) -> bool {
        self.rows.iter().any(|(own, _)| own == name)
    }

    /// Who asks a service.
    pub(in crate::request) fn users(&self, name: &StableName) -> Option<&String> {
        let mut rows = self.rows.iter();
        rows.find(|(own, _)| own == name)?.1.as_ref()
    }

    /// The places below a frame: the tables with the services beside them or
    /// below them, in one to four columns.
    pub(super) fn places<'a>(
        &self,
        boxes: &[&'a PictureBox],
        frame: &Rect,
        place: impl Fn(&Rect) -> Boxes<'a>,
    ) -> Vec<Boxes<'a>> {
        // A removed row keeps its number: the others stay where they are.
        let rows = self.rows.iter().enumerate();
        let rows = rows.filter_map(|(at, (name, _))| {
            let mut boxes = boxes.iter();
            Some((at, *boxes.find(|item| item.part == *name)?))
        });
        let rows: Vec<_> = rows.collect();
        let most = i32::try_from(self.rows.len()).unwrap_or(MOST_COLUMNS);
        let mut found = Vec::new();
        for columns in 1..=most.min(MOST_COLUMNS) {
            let wide = columns * (self.width + PAD) + PAD;
            let at = |x: i32, y: i32| {
                let rects = rows.iter().map(|(at, item)| {
                    let at = i32::try_from(*at).unwrap_or(0);
                    let rect = Rect {
                        x: x + PAD + at % columns * (self.width + PAD),
                        y: y + HEAD + at / columns * STEP,
                        width: self.width,
                        height: ROW,
                    };
                    (*item, rect)
                });
                rects.collect::<Boxes>()
            };
            let top = outside::top(frame);
            let mut below = place(frame);
            let low = below.iter().map(|(_, rect)| rect.bottom()).max();
            let y = low.map_or(top, |low| outside::next_row(low, 0));
            below.extend(at(frame.x, y));
            found.push(below);
            let left = frame.width - wide - GAP;
            if left >= BESIDE && low.is_some() {
                let mut beside = place(&Rect {
                    width: left,
                    ..*frame
                });
                beside.extend(at(on_grid(frame.right() - wide), top));
                found.push(beside);
            }
        }
        found
    }

    /// The frame around the rows.
    pub(in crate::request) fn group(&self, outside: &[(&PictureBox, Rect)]) -> Option<Group> {
        let rows = outside.iter().filter(|(item, _)| self.has(&item.part));
        let all = rows.map(|(_, rect)| *rect).reduce(|a, b| {
            let (x, y) = (a.x.min(b.x), a.y.min(b.y));
            Rect {
                x,
                y,
                width: a.right().max(b.right()) - x,
                height: a.bottom().max(b.bottom()) - y,
            }
        })?;
        Some(Group {
            end: group_name(),
            text: self.text.clone(),
            rect: around(&all),
        })
    }
}

/// The quiet frame around some rows, with the room for its head.
pub(super) fn around(rows: &Rect) -> Rect {
    Rect {
        x: rows.x - PAD,
        y: rows.y - HEAD,
        width: rows.width + 2 * PAD,
        height: on_grid(rows.height + HEAD + PAD / 2),
    }
}
