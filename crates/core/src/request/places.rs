//! The places of the picture of a request (33b, "The core"): the page only
//! draws them.

use super::drawing::Drawing;
use super::layout::Group;
use super::shapes::{GRID, Rect, text_width};
use super::{Item, Look, Request};
use crate::levels::{Band, LevelPicture};
use crate::places::{
    Arrow, BoxPlace, Decimal, Direction, FramePlace, GroupPlace, HeadPlace, LevelPlaces, LinePlace,
    QuietPlace, QuietPlaces, RequestPlace, RowPlace, WordPlace, path_places,
};
use ikarita_model::StableName;

/// The length of an arrow head: the path ends at its start.
const ARROW: i32 = 7;
/// The radius of a corner.
const RADIUS: i32 = 8;

pub(crate) fn decimal(value: i32) -> Decimal {
    Decimal::from_tenths(i64::from(value) * 10)
}

/// The places with the removed boxes, and those of now when they are not
/// the same.
pub(crate) fn places(picture: &LevelPicture, request: &Request) -> LevelPlaces {
    let mut placed = Drawing::new(picture, request, &request.items, true).places();
    let removed =
        picture.boxes.iter().any(|item| item.removed) || picture.lines.iter().any(|l| l.removed);
    if removed {
        let mut items = request.items.clone();
        keep_now(&mut items);
        let mut now = Drawing::new(picture, request, &items, false).places();
        // The lines keep the positions of the lines of the level.
        let mut lines = now.lines.into_iter();
        now.lines = placed
            .lines
            .iter()
            .map(|line| match line.removed {
                true => line.clone(),
                false => lines.next().unwrap_or_else(|| line.clone()),
            })
            .collect();
        placed.now = Some(Box::new(now));
    }
    placed
}

fn keep_now(items: &mut Vec<Item>) {
    items.retain(|item| !item.removed);
    for item in items {
        keep_now(&mut item.items);
    }
}

impl Drawing<'_> {
    fn places(&self) -> LevelPlaces {
        let (width, height) = self.size();
        let frame = self.layout.frame;
        let routed = self.routes();
        let mut boxes: Vec<BoxPlace> = self
            .layout
            .boxes
            .iter()
            .map(|placed| {
                let mut place = box_place(placed.item, &placed.rect);
                let found = self.picture.boxes.iter();
                if self.request.inside.is_some()
                    && let Some(own) = found.into_iter().find(|own| own.part == place.part)
                {
                    place.band = own.band;
                }
                if let Some(own) = &self.request.repository {
                    place.kind = own.kinds.get(&place.part).cloned();
                }
                place
            })
            .collect();
        boxes.extend(self.outside.iter().map(|(item, rect)| BoxPlace {
            part: item.part.clone(),
            band: item.band,
            removed: item.removed,
            change_only: item.removed,
            row: 1,
            x: decimal(rect.x),
            y: decimal(rect.y),
            width: decimal(rect.width),
            height: decimal(rect.height),
            look: None,
            name: None,
            text: self.request.notes.get(&item.part).cloned(),
            kind: None,
            aside: self.request.lists.get(&item.part).cloned(),
        }));
        // A service in its frame is a row, with who asks it (33j).
        let services = self.request.repository.as_ref();
        if let Some(services) = services.and_then(|own| own.services.as_ref()) {
            for place in boxes.iter_mut().filter(|own| services.has(&own.part)) {
                place.look = Some(Look::Small);
                place.text = services.users(&place.part).cloned();
            }
        }
        let looks = &self.request.lines;
        let lines = routed
            .routes
            .iter()
            .map(|(at, route)| {
                let line = &self.picture.lines[*at];
                let (path, arrow) = path_of(route);
                LinePlace {
                    from: line.from.clone(),
                    to: line.to.clone(),
                    removed: line.removed,
                    path,
                    arrow,
                    word: routed.words.get(at).and_then(|rect| {
                        let text = looks[*at].word.as_deref()?;
                        Some(word_place(text, rect))
                    }),
                    quiet: looks[*at].quiet,
                }
            })
            .collect();
        let head_text = self.picture.head.clone().unwrap_or_default();
        let mut head = HeadPlace {
            x: decimal(frame.x + 24),
            y: decimal(frame.y + 10),
            width: decimal(text_width(&head_text, 74) + 24).min(decimal(frame.width - 48)),
            height: decimal(28),
            text: head_text,
        };
        if self.request.repository.is_some() {
            head.y = decimal(GRID);
            head.width = decimal(text_width(&head.text, 74) + 24);
        }
        // The path is above the middle of the frame.
        let middle = f64::from(frame.x + frame.width / 2);
        let mut path = match self.request.repository {
            // The picture has no frame around it to name.
            Some(_) => Vec::new(),
            None => path_places(self.picture, middle, 24.0),
        };
        // A long path above a small folder starts at the left border.
        let first = path.first().map_or(0.0, |first| first.x.value());
        let cut = f64::from(GRID) - first;
        if self.request.inside.is_some() && cut > 0.0 {
            for item in &mut path {
                item.x = Decimal::of(item.x.value() + cut);
            }
        }
        let ends = path
            .last()
            .map_or(0.0, |last| last.x.value() + last.width.value());
        #[allow(clippy::cast_possible_truncation)]
        let width = width.max(ends.ceil() as i32 + GRID);
        let contains = path.last().map(|last| {
            let x = last.x.value() + last.width.value() / 2.0;
            let y = last.y.value() + last.height.value();
            let to = x.min(f64::from(frame.right() - 2 * GRID));
            let turn = match to < x {
                true => format!("V{}H{}", y + f64::from(GRID), Decimal::of(to)),
                false => String::new(),
            };
            format!("M{} {y}{turn}V{}", Decimal::of(x), frame.y)
        });
        let rows = &self.layout.rows;
        let mut requests = routed.requests.iter().map(|own| {
            let (path, arrow) = path_of(&own.route);
            RequestPlace {
                part: own.part.clone(),
                path,
                arrow,
                word: word_place(self.way(own.part.as_ref()), &own.word),
                others: Vec::new(),
            }
        });
        // The picture of a folder that no request reaches is one too (33i).
        let is_own = self.request.inside.is_some() || self.request.repository.is_some();
        let none = is_own.then(|| RequestPlace {
            part: None,
            path: String::new(),
            arrow: path_of(&[]).1,
            word: word_place("", &Rect::default()),
            others: Vec::new(),
        });
        LevelPlaces {
            open: self.picture.open.clone(),
            width: u64::try_from(width).unwrap_or(0),
            height: u64::try_from(height).unwrap_or(0),
            row_count: 1 + usize::from(!self.outside.is_empty()),
            frame: self.request.repository.is_none().then(|| FramePlace {
                x: decimal(frame.x),
                y: decimal(frame.y),
                width: decimal(frame.width),
                height: decimal(frame.height),
                height_now: decimal(frame.height),
            }),
            open_part: None,
            quiet: self.quiet(),
            head: Some(head),
            path,
            contains,
            boxes,
            lines,
            rows: rows
                .iter()
                .map(|row| RowPlace {
                    part: row.holder.clone(),
                    text: row.name.clone(),
                    note: row.note.map(str::to_owned),
                    more: row.more,
                    x: decimal(row.rect.x),
                    y: decimal(row.rect.y),
                    width: decimal(row.rect.width),
                })
                .collect(),
            request: requests.next().or(none).map(|first| RequestPlace {
                others: requests.collect(),
                ..first
            }),
            groups: self.layout.groups.iter().map(group_place).collect(),
            flow: None,
            now: None,
        }
    }

    /// The word on a line from the left: how the work comes in.
    fn way(&self, part: Option<&StableName>) -> &'static str {
        let own = self.request.repository.as_ref();
        let own = own.and_then(|own| own.ways.get(part?));
        own.copied().unwrap_or("request")
    }

    fn quiet(&self) -> Option<QuietPlaces> {
        let (_, first) = self.layout.quiet.first()?;
        let boxes = self.layout.quiet.iter();
        Some(QuietPlaces {
            width: decimal(first.width),
            boxes: boxes
                .map(|(folder, rect)| {
                    let (x, y) = (decimal(rect.x), decimal(rect.y));
                    QuietPlace::new(folder, x, y, decimal(rect.width))
                })
                .collect(),
        })
    }
}

fn group_place(group: &Group) -> GroupPlace {
    let rect = &group.rect;
    GroupPlace {
        text: group.text.clone(),
        x: decimal(rect.x),
        y: decimal(rect.y),
        width: decimal(rect.width),
        height: decimal(rect.height),
    }
}

fn word_place(text: &str, rect: &Rect) -> WordPlace {
    WordPlace {
        text: text.to_owned(),
        x: decimal(rect.x),
        y: decimal(rect.y + rect.height - 4),
    }
}

fn box_place(item: &Item, rect: &Rect) -> BoxPlace {
    BoxPlace {
        part: item.part.clone(),
        band: Band::Code,
        removed: item.removed,
        change_only: item.removed,
        row: 0,
        x: decimal(rect.x),
        y: decimal(rect.y),
        width: decimal(rect.width),
        height: decimal(rect.height),
        look: Some(item.look),
        name: Some(item.name.clone()),
        text: item.text.clone(),
        kind: None,
        aside: item.about.clone(),
    }
}

/// The path of a route with round corners, and its arrow head.
pub(crate) fn path_of(route: &[(i32, i32)]) -> (String, Arrow) {
    let ([first, .., before, last] | [first @ before, last]) = route else {
        let zero = decimal(0);
        let arrow = Arrow {
            x: zero,
            y: zero,
            direction: Direction::Down,
        };
        return (String::new(), arrow);
    };
    let step = |a: &(i32, i32), b: &(i32, i32)| ((b.0 - a.0).signum(), (b.1 - a.1).signum());
    let length = |a: &(i32, i32), b: &(i32, i32)| (b.0 - a.0).abs() + (b.1 - a.1).abs();
    let mut path = format!("M{} {}", first.0, first.1);
    for three in route.windows(3) {
        let (a, b, c) = (&three[0], &three[1], &three[2]);
        let radius = RADIUS.min(length(a, b) / 2).min(length(b, c) / 2);
        let (into, out) = (step(a, b), step(b, c));
        path.push_str(&format!(
            "L{} {}Q{} {} {} {}",
            b.0 - into.0 * radius,
            b.1 - into.1 * radius,
            b.0,
            b.1,
            b.0 + out.0 * radius,
            b.1 + out.1 * radius
        ));
    }
    let end = step(before, last);
    path.push_str(&format!(
        "L{} {}",
        last.0 - end.0 * ARROW,
        last.1 - end.1 * ARROW
    ));
    let arrow = Arrow {
        x: decimal(last.0),
        y: decimal(last.1),
        direction: match end {
            (1, _) => Direction::Right,
            (-1, _) => Direction::Left,
            (_, -1) => Direction::Up,
            _ => Direction::Down,
        },
    };
    (path, arrow)
}
