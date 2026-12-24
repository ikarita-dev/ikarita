//! The places of the picture of a request (33b, "The core"): the page only
//! draws them.

use super::drawing::Drawing;
use super::layout::TEXT;
use super::shapes::{Rect, text_width};
use super::{Item, Request};
use crate::levels::{Band, LevelPicture};
use crate::places::{
    Arrow, AsidePlace, BoxPlace, Decimal, Direction, FramePlace, HeadPlace, LevelPlaces, LinePlace,
    RequestPlace, RowPlace, WordPlace, head_width, path_places,
};

/// The length of an arrow head: the path ends at its start.
const ARROW: i32 = 7;
/// The radius of a corner.
const RADIUS: i32 = 8;

pub(super) fn decimal(value: i32) -> Decimal {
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
            .map(|placed| box_place(placed.item, &placed.rect))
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
            text: None,
        }));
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
        let head = HeadPlace {
            x: decimal(frame.x + 24),
            y: decimal(frame.y + 10),
            width: head_width(&head_text),
            height: decimal(28),
            text: head_text,
        };
        // The path is above the middle of the frame.
        let middle = f64::from(frame.x + frame.width / 2);
        let path = path_places(self.picture, middle, 24.0);
        let contains = path.last().map(|last| {
            let x = Decimal::of(last.x.value() + last.width.value() / 2.0);
            format!("M{x} {}V{}", last.y.value() + last.height.value(), frame.y)
        });
        let rows = &self.layout.rows;
        LevelPlaces {
            open: self.picture.open.clone(),
            width: u64::try_from(width).unwrap_or(0),
            height: u64::try_from(height).unwrap_or(0),
            row_count: 1 + usize::from(!self.outside.is_empty()),
            frame: Some(FramePlace {
                x: decimal(frame.x),
                y: decimal(frame.y),
                width: decimal(frame.width),
                height: decimal(frame.height),
                height_now: decimal(frame.height),
            }),
            open_part: None,
            aside: self.aside(&head),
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
            request: routed.request.as_ref().map(|(route, rect)| {
                let (path, arrow) = path_of(route);
                RequestPlace {
                    path,
                    arrow,
                    word: word_place("request", rect),
                }
            }),
            now: None,
        }
    }

    /// The names of the folders with no box, at the right of the head.
    fn aside(&self, head: &HeadPlace) -> Option<AsidePlace> {
        let (_, list) = self.request.head.as_ref()?;
        if list.is_empty() {
            return None;
        }
        let frame = self.layout.frame;
        // A whole number of points: the head is far below the limit.
        #[allow(clippy::cast_possible_truncation)]
        let start = (head.x.value() + head.width.value()).ceil() as i32 + 24;
        let end = frame.right() - 24;
        let width = text_width(list, TEXT).min(end - start);
        (width > 60).then(|| AsidePlace {
            text: list.clone(),
            x: decimal(end - width),
            y: decimal(frame.y + 10),
            width: decimal(width),
        })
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
    }
}

/// The path of a route with round corners, and its arrow head.
fn path_of(route: &[(i32, i32)]) -> (String, Arrow) {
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
