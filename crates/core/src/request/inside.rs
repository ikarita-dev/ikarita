//! The picture of an open folder (33i): how the work comes in, its files as
//! rows, the files outside that it uses with what each one does, and the
//! tables and the services below.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Role, StableName};

use super::changed::More;
use super::level::{line, shown_lines};
use super::{Item, LineLook, Look, Request, all_items};
use crate::levels::{Band, Level, LevelLine, MapLevels, PictureBox};

mod files;
mod layout;
mod lines;
mod outside;
mod rows;
mod tables;
mod words;

use files::Files;
pub(super) use layout::{layout, outside_boxes};
use lines::{Drawn, Lines};

/// What the picture of an open folder has besides its rows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inside {
    /// Who asks the folder: the code before the routes, then each folder
    /// with files that use it.
    pub left: Vec<Item>,
    /// The folders and the files outside that it uses.
    pub right: Vec<Item>,
    /// How many URLs the files of the folder answer.
    pub urls: usize,
}

/// The level of an open folder with its picture; the level as it is when the
/// open part is no folder of an App.
pub(super) fn with_inside(
    now: &MapLevels,
    before: Option<&MapLevels>,
    work: &super::Work,
    level: Level,
) -> Level {
    let Some(files) = Files::new(now, work, level.open.as_ref()) else {
        return level;
    };
    let old = before.and_then(|before| Files::new(before, work, level.open.as_ref()));
    let mut items = files.rows();
    if let Some(old) = &old {
        rows::add_removed(&mut items, &files, old);
    }
    let around = files.around(&items);
    let mut inside = Inside {
        left: around.left,
        right: around.right,
        urls: files.url_count(),
    };
    let (mut found, mut old_pairs) = (Lines::default(), BTreeSet::new());
    let drawn: Drawn = [&items, &inside.left, &inside.right]
        .into_iter()
        .flat_map(|list| all_items(list))
        .map(|item| (item.part.clone(), item.look == Look::Frame))
        .collect();
    files.lines(&drawn, &mut found);
    let mut removed = Lines::default();
    if let Some(old) = &old {
        old.lines(&drawn, &mut removed);
        old_pairs = removed.pairs.keys().cloned().collect();
    }
    words::requests(&mut items, &mut inside, &found);
    let mut lines: BTreeMap<(StableName, StableName), (LevelLine, LineLook)> = BTreeMap::new();
    for (own, index, gone) in [(found, &now.index, false)]
        .into_iter()
        .chain(before.map(|before| (removed, &before.index, true)))
    {
        for (pair, line_of) in own.pairs {
            lines.entry(pair).or_insert_with_key(|pair| {
                let line = line(index.map, pair, &line_of.behind, gone);
                (line, line_of.look)
            });
        }
    }
    let boxes = boxes(
        now,
        before,
        &items,
        &inside,
        lines.values().map(|own| &own.0),
    );
    let (lines, looks): (Vec<LevelLine>, Vec<LineLook>) = lines.into_values().unzip();
    let mut facts = level.facts;
    facts.relations = shown_lines(&lines, &looks);
    facts.outside = inside.left.len()
        + inside.right.len()
        + boxes
            .iter()
            .filter(|item| !item.removed && !drawn.contains_key(&item.part))
            .count();
    let notes = files.notes(&drawn, &boxes);
    Level {
        boxes,
        lines,
        facts,
        request: Some(Request {
            items,
            more: files.more,
            lines: looks,
            before: old_pairs,
            notes,
            inside: Some(inside),
        }),
        ..level
    }
}

/// The boxes of the picture, by part.
fn boxes<'l>(
    now: &MapLevels,
    before: Option<&MapLevels>,
    items: &[Item],
    inside: &Inside,
    lines: impl Iterator<Item = &'l LevelLine>,
) -> Vec<PictureBox> {
    let mut found: BTreeMap<StableName, PictureBox> = BTreeMap::new();
    let bands = [
        (items, Band::Code),
        (&inside.left, Band::UsesLevel),
        (&inside.right, Band::UsedByLevel),
    ];
    for (list, band) in bands {
        for item in all_items(list) {
            found.insert(
                item.part.clone(),
                PictureBox {
                    part: item.part.clone(),
                    band,
                    removed: item.removed,
                    outside: false,
                },
            );
        }
    }
    for name in lines.flat_map(|line| [&line.from, &line.to]) {
        let part = |levels: &MapLevels| {
            let at = levels.index.find(name)?;
            Some(levels.index.part(at).role)
        };
        let is_now = part(now);
        let Some(role) = is_now.or_else(|| before.and_then(part)) else {
            continue;
        };
        let is_open = || {
            now.index
                .find(name)
                .is_some_and(|at| !now.index.children[at].is_empty())
        };
        if found.contains_key(name) || (role == Role::Inside && is_open()) {
            continue;
        }
        found.insert(
            name.clone(),
            PictureBox {
                part: name.clone(),
                band: match role {
                    Role::Data => Band::Store,
                    Role::Job => Band::UsesLevel,
                    _ => Band::UsedByLevel,
                },
                removed: is_now.is_none(),
                outside: role == Role::Outside,
            },
        );
    }
    found.into_values().collect()
}

/// A row with nothing more to say.
fn row(part: &StableName, name: String, text: Option<String>) -> Item {
    Item {
        part: part.clone(),
        look: Look::Small,
        stations: BTreeSet::new(),
        name,
        text,
        about: None,
        items: Vec::new(),
        rows: Vec::new(),
        more: More::default(),
        removed: false,
        calls: false,
        answers: false,
        declares: false,
        whole: false,
        leaf: None,
        opened: None,
    }
}
