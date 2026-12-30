//! The places of a flow in the form of each level (33d, "The core"): the
//! page only draws them.

use super::layout::{LEFT, Layout, Placed, TOP};
use super::lines::shared_lines;
use super::roads::Roads;
use super::{Column, FlowPicture, folder_box};
use crate::levels::{Band, LevelPicture};
use crate::places::{
    Arrow, BoxPlace, Decimal, FramePlace, HeadPlace, LevelPlaces, LinePlace, QuietPlace,
    QuietPlaces, RequestPlace, RowPlace, WordPlace, path_places,
};
use crate::request::{Look, Rect, decimal, drawn, text_width};

/// One line that several boxes share: its path with each branch, and an
/// arrow head for each box at its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedPlace {
    pub path: String,
    pub arrows: Vec<Arrow>,
    pub word: WordPlace,
}

/// What only the places of a flow have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowPlaces {
    pub shared: Vec<SharedPlace>,
    /// The words above the helpers.
    pub captions: Vec<WordPlace>,
    pub summary: String,
}

/// The places with the removed boxes, and those of now when they are not
/// the same.
pub(crate) fn places(picture: &LevelPicture, flow: &FlowPicture) -> LevelPlaces {
    let mut placed = drawing(picture, flow, true);
    let removed = picture.boxes.iter().any(|item| item.removed)
        || picture.lines.iter().any(|line| line.removed);
    if removed {
        placed.now = Some(Box::new(drawing(picture, flow, false)));
    }
    placed
}

fn word_place(text: &str, x: i32, y: i32) -> WordPlace {
    WordPlace {
        text: text.to_owned(),
        x: decimal(x),
        y: decimal(y),
    }
}

fn box_place(part: &ikarita_model::StableName, name: &str, look: Look, rect: &Rect) -> BoxPlace {
    BoxPlace {
        part: part.clone(),
        band: Band::Code,
        removed: false,
        change_only: false,
        row: 0,
        x: decimal(rect.x),
        y: decimal(rect.y),
        width: decimal(rect.width),
        height: decimal(rect.height),
        look: Some(look),
        name: Some(name.to_owned()),
        text: None,
        kind: None,
        aside: None,
    }
}

fn some(text: String) -> Option<String> {
    (!text.is_empty()).then_some(text)
}

fn boxes(flow: &FlowPicture, layout: &Layout) -> Vec<BoxPlace> {
    let mut boxes = vec![BoxPlace {
        text: Some(super::texts::count(flow.files, "file", "files")),
        ..box_place(
            &folder_box(&flow.source),
            &flow.name,
            Look::Frame,
            &layout.source,
        )
    }];
    if let Some((pages, rect)) = flow.pages.as_ref().zip(layout.pages) {
        boxes.push(box_place(
            &folder_box(&pages.path),
            &pages.name,
            Look::Frame,
            &rect,
        ));
    }
    for own in &layout.boxes {
        let item = own.item;
        let place = match own.lines {
            Some(lines) => BoxPlace {
                kind: Some(item.kind.clone()),
                aside: item.aside.clone(),
                text: some(lines.join("\n")),
                ..box_place(&item.part, &item.name, Look::Large, &own.rect)
            },
            None => BoxPlace {
                text: some(item.small.clone()),
                ..box_place(&item.part, &item.name, Look::Small, &own.rect)
            },
        };
        boxes.push(BoxPlace {
            removed: item.removed,
            change_only: item.removed,
            ..place
        });
    }
    for (browser, rect) in flow.browsers.iter().zip(&layout.browsers) {
        boxes.push(BoxPlace {
            kind: Some(browser.kind.clone()),
            text: some(browser.lines.join("\n")),
            ..box_place(&browser.part, &browser.name, Look::Large, rect)
        });
    }
    boxes.extend(layout.outside.iter().map(|(item, rect, row)| BoxPlace {
        band: item.band,
        removed: item.removed,
        change_only: item.removed,
        row: 1 + row,
        look: None,
        name: None,
        text: flow.notes.get(&item.part).cloned(),
        ..box_place(&item.part, "", Look::Large, rect)
    }));
    boxes
}

fn rows(flow: &FlowPicture, layout: &Layout) -> Vec<RowPlace> {
    let row = |part: &str, text: &str, note: Option<&String>, more: bool, x, y, width| RowPlace {
        part: folder_box(part),
        text: text.to_owned(),
        note: note.cloned(),
        more,
        x: decimal(x),
        y: decimal(y),
        width: decimal(width),
    };
    let mut rows = Vec::new();
    if let Some((pages, rect)) = flow.pages.as_ref().zip(layout.pages) {
        let mut y = rect.y + 36;
        for own in &pages.rows {
            let note = own.note.as_ref();
            rows.push(row(
                &pages.path,
                &own.name,
                note,
                false,
                rect.x,
                y,
                rect.width,
            ));
            y += 24;
        }
        if flow.more.count > 0 {
            let text = flow.more.text();
            rows.push(row(&pages.path, &text, None, true, rect.x, y, rect.width));
        }
    }
    if let Some(rect) = layout.more {
        let text = flow.more_helpers.text();
        rows.push(row(
            &flow.source,
            &text,
            None,
            true,
            rect.x,
            rect.y,
            rect.width,
        ));
    }
    rows
}

fn lines(picture: &LevelPicture, flow: &FlowPicture, layout: &Layout, all: bool) -> Vec<LinePlace> {
    let roads = Roads { layout, flow };
    let mut number = 0;
    // Two lines can come to one box at the same place: one word is for both.
    let mut said: Vec<(&str, i32, i32)> = Vec::new();
    picture
        .lines
        .iter()
        .zip(&flow.lines)
        .map(|(line, look)| {
            let road = if all || !line.removed {
                roads.road(&line.from, &line.to, number, !look.quiet)
            } else {
                Vec::new()
            };
            number += i32::from(!look.quiet);
            let (path, arrow) = drawn(&road);
            let word = look.word.as_deref().and_then(|text| {
                let [.., before, end] = road[..] else {
                    return None;
                };
                let (x, y) = if before.0 != end.0 {
                    (before.0 + 8, end.1 - 9)
                } else {
                    (end.0 + 8, (end.1 - 18).max(before.1 + 12))
                };
                let is_near = |own: &(&str, i32, i32)| {
                    own.0 == text && (own.1 - x).abs() < 30 && (own.2 - y).abs() < 12
                };
                if said.iter().any(is_near) {
                    return None;
                }
                said.push((text, x, y));
                Some(word_place(text, x, y))
            });
            LinePlace {
                from: line.from.clone(),
                to: line.to.clone(),
                removed: line.removed,
                path,
                arrow,
                word,
                quiet: look.quiet,
            }
        })
        .collect()
}

/// The line of a request into a way in.
fn request(own: &Placed) -> RequestPlace {
    let y = super::roads::into(own);
    let (path, arrow) = drawn(&[(12, y), (own.rect.x, y)]);
    RequestPlace {
        part: Some(own.item.part.clone()),
        path,
        arrow,
        word: word_place("request", 12, y - 9),
        others: Vec::new(),
    }
}

fn drawing(picture: &LevelPicture, flow: &FlowPicture, all: bool) -> LevelPlaces {
    let layout = Layout::new(picture, flow, all);
    let (width, height) = layout.size();
    let frame = layout.frame;
    let head = picture.head.clone().unwrap_or_default();
    let path = path_places(picture, f64::from(frame.x + frame.width / 2), 12.0);
    let contains = path.last().map(|last| {
        let x = Decimal::of(last.x.value() + last.width.value() / 2.0);
        format!("M{x} {}V{}", last.y.value() + last.height.value(), frame.y)
    });
    let mut ways = layout
        .boxes
        .iter()
        .filter(|own| own.item.column == Column::WayIn && !own.item.removed)
        .map(request);
    LevelPlaces {
        open: picture.open.clone(),
        width: u64::try_from(width).unwrap_or(0),
        height: u64::try_from(height).unwrap_or(0),
        row_count: 1 + layout.outside.last().map_or(0, |(_, _, row)| row + 1),
        frame: Some(FramePlace {
            x: decimal(LEFT),
            y: decimal(TOP),
            width: decimal(frame.width),
            height: decimal(frame.height),
            height_now: decimal(frame.height),
        }),
        open_part: None,
        quiet: layout.quiet.first().map(|(_, first)| QuietPlaces {
            width: decimal(first.width),
            boxes: layout
                .quiet
                .iter()
                .map(|(folder, rect)| {
                    let (x, y) = (decimal(rect.x), decimal(rect.y));
                    QuietPlace::new(folder, x, y, decimal(rect.width))
                })
                .collect(),
        }),
        head: Some(HeadPlace {
            x: decimal(frame.x + 12),
            y: decimal(frame.y + 4),
            width: decimal(text_width(&head, 74) + 24).min(decimal(frame.width - 48)),
            height: decimal(28),
            text: head,
        }),
        path,
        contains,
        boxes: boxes(flow, &layout),
        lines: lines(picture, flow, &layout, all),
        rows: rows(flow, &layout),
        request: ways.next().map(|first| RequestPlace {
            part: None,
            others: ways.collect(),
            ..first
        }),
        groups: Vec::new(),
        flow: Some(FlowPlaces {
            shared: shared_lines(picture, flow, &layout),
            captions: layout
                .caption
                .iter()
                .map(|(x, y)| word_place("helpers · used by", *x, *y))
                .collect(),
            summary: flow.summary.clone(),
        }),
        now: None,
    }
}
