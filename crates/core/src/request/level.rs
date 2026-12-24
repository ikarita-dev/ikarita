//! The level of an App with a request (33b, "The core"): the boxes of the
//! open folders in place of the parts directly in the App, and the lines
//! between them.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Map, Role, StableName};

use super::items::{Builder, cut};
use super::layout::Layout;
use super::lines::Boxes;
use super::outside;
use super::{Item, LineLook, Request, all_items};
use crate::levels::{Band, Index, Level, LevelLine, MapLevels, PictureBox, RelationKey};

/// The most items of a frame (33a), then fewer until the picture is
/// readable in a window of 1440 × 900 at 80 % (33b).
const MOST: [usize; 5] = [12, 10, 8, 6, 4];
const WIDTH: i32 = 1460;
const HEIGHT: i32 = 930;

/// The level as the picture of a request, when its open part is an App with
/// a way in and an answer; else the level as it is.
pub(crate) fn with_request(now: &MapLevels, before: Option<&MapLevels>, level: Level) -> Level {
    let Some(app) = level.open.clone() else {
        return level;
    };
    let index = &now.index;
    let Some(at) = index
        .find(&app)
        .filter(|&at| !index.is_folder(at) && index.part(at).role == Role::App)
    else {
        return level;
    };
    let builder = Builder {
        now: index,
        before: before.map(|before| &before.index),
    };
    if !builder.has_request(at) {
        return level;
    }
    let all = builder.items(at);
    let mut items = Vec::new();
    let mut more = 0;
    for most in MOST {
        items.clone_from(&all);
        more = cut(&mut items, &mut Vec::new(), most);
        let layout = Layout::new(&app, &items, more, 0, 0);
        let outside = if index.map.parts.iter().any(|part| part.role == Role::Data) {
            outside::ROOM
        } else {
            0
        };
        if layout.frame.width + outside::SIDES <= WIDTH
            && layout.frame.height + outside + outside::ABOVE <= HEIGHT
        {
            break;
        }
    }
    make(
        index,
        before.map(|before| &before.index),
        level,
        items,
        more,
    )
}

fn make(
    index: &Index,
    before: Option<&Index>,
    level: Level,
    items: Vec<Item>,
    more: usize,
) -> Level {
    let app = level
        .open
        .clone()
        .unwrap_or_else(|| StableName::from_text(""));
    let boxes = Boxes::new(&app, &items);
    let pairs = boxes.pairs(index);
    let looks = boxes.looks(index.map, &pairs);
    let mut lines: BTreeMap<(StableName, StableName), (LevelLine, LineLook)> = BTreeMap::new();
    let mut add = |map: &Map, pairs: super::lines::Pairs, looks: Vec<LineLook>, removed: bool| {
        for ((pair, behind), look) in pairs.into_iter().zip(looks) {
            lines
                .entry(pair)
                .or_insert_with_key(|pair| (line(map, pair, &behind, removed), look));
        }
    };
    add(index.map, pairs, looks, false);
    let mut old = BTreeSet::new();
    if let Some(before) = before {
        let pairs = boxes.pairs(before);
        old = pairs.keys().cloned().collect();
        let looks = boxes.looks(before.map, &pairs);
        add(before.map, pairs, looks, true);
    }
    // The boxes outside the App: the ends that are no item.
    let mut outside: BTreeMap<StableName, PictureBox> = BTreeMap::new();
    let mut outside_now = 0;
    for (line, _) in lines.values() {
        for (end, band) in [(&line.from, Band::UsesLevel), (&line.to, Band::UsedByLevel)] {
            if boxes.items.contains_key(end) || outside.contains_key(end) {
                continue;
            }
            let in_now = index.find(end);
            let part = match in_now {
                Some(at) => index.part(at),
                None => match before.and_then(|before| Some(before.part(before.find(end)?))) {
                    Some(part) => part,
                    None => continue,
                },
            };
            outside_now += usize::from(in_now.is_some());
            outside.insert(
                end.clone(),
                PictureBox {
                    part: end.clone(),
                    band: if part.role == Role::Data {
                        Band::Store
                    } else {
                        band
                    },
                    removed: in_now.is_none(),
                    outside: part.role == Role::Outside,
                },
            );
        }
    }
    let mut all: Vec<PictureBox> = all_items(&items)
        .into_iter()
        .map(|item| PictureBox {
            part: item.part.clone(),
            band: Band::Code,
            removed: item.removed,
            outside: false,
        })
        .chain(outside.into_values())
        .collect();
    all.sort_by(|a, b| a.part.cmp(&b.part));
    let (lines, looks): (Vec<LevelLine>, Vec<LineLook>) = lines.into_values().unzip();
    let mut facts = level.facts;
    facts.outside = outside_now;
    facts.relations = lines
        .iter()
        .zip(&looks)
        .filter(|(line, look)| !line.removed && !look.quiet)
        .count();
    Level {
        boxes: all,
        lines,
        facts,
        request: Some(Request {
            items,
            more,
            lines: looks,
            before: old,
            head: None,
        }),
        ..level
    }
}

fn line(map: &Map, pair: &(StableName, StableName), behind: &[usize], removed: bool) -> LevelLine {
    let relations: Vec<_> = behind
        .iter()
        .map(|&number| &map.relations[number])
        .collect();
    let (from, to) = pair;
    let direct = relations
        .iter()
        .find(|relation| &relation.from == from && &relation.to == to)
        .map(|relation| (*relation).clone());
    LevelLine {
        from: from.clone(),
        to: to.clone(),
        removed,
        exact: relations.iter().any(|relation| relation.exact),
        inside_count: relations.len() - usize::from(direct.is_some()),
        direct,
        behind: relations
            .iter()
            .map(|relation| RelationKey {
                from: relation.from.clone(),
                to: relation.to.clone(),
            })
            .collect(),
    }
}
