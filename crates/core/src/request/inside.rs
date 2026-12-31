//! The picture of an open folder (33i): how the work comes in, its files as
//! rows, the files outside that it uses with what each one does, and the
//! tables and the services below.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Role, StableName};

use super::changed::{Changed, More};
use super::level::{line, shown_lines};
use super::{Item, LineLook, Look, Request, all_items};
use crate::levels::{Band, Level, LevelLine, MapLevels, PictureBox};

mod asks;
mod by_file;
mod cards;
mod columns;
mod crates;
mod files;
mod jobs;
mod joins;
mod layout;
mod lines;
mod others;
mod outside;
mod package_tree;
mod rank;
mod rows;
mod sides;
mod stores;
mod tables;
mod totals;
mod used;
mod ways;
mod words;

pub(crate) use by_file::package_levels;
pub(super) use columns::COLUMNS;
use files::Files;
pub(super) use layout::{high_of, layout, outside_boxes, size_of};
use lines::{Drawn, Lines};
pub(super) use rows::MOST as ROWS;
pub(super) use tables::{asks, table_lines};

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
    /// How many tables the files of the folder of a Rust app ask.
    pub tables: usize,
    /// True for a folder of a crate.
    pub is_crate: bool,
    /// True when the App has routes that the reader does not read.
    pub can_miss_urls: bool,
    pub is_go: bool,
    /// True when the stack has the joined lines and the short words.
    pub joins: bool,
    /// True when a file of the folder has a route that its reader does not read.
    pub has_unread: bool,
    /// How many of the items the short picture has too, in the picture with
    /// each file; else 0.
    pub first: usize,
}

/// The level of an open folder with its picture; the level as it is when the
/// open part is no folder of an App. With `changed`, the level also has its
/// picture of the view Change when this one hides something that changed. A
/// folder with more files than rows also has the picture with all of them.
pub(super) fn with_inside(
    now: &MapLevels,
    before: Option<&MapLevels>,
    changed: Option<&Changed>,
    work: &super::Work,
    level: Level,
) -> Level {
    let mut best = make(now, before, None, work, level.clone(), false);
    let hides = best.request.as_ref().is_some_and(|request| {
        let sides = request.inside.iter();
        let sides = sides.flat_map(|own| [&own.left, &own.right]);
        let all = sides.chain([&request.items]).flat_map(|own| all_items(own));
        all.map(|item| item.more)
            .chain([request.more])
            .any(|more| more.count > 0)
    });
    let has_more = best.request.as_ref().is_some_and(|own| {
        let left = own.inside.iter().flat_map(|own| &own.left);
        own.more.count > 0
            || left
                .filter(|item| jobs::is_frame(item))
                .any(|item| item.more.count > 0)
    });
    if has_more
        && best
            .request
            .as_ref()
            .is_some_and(|own| own.inside.is_some())
    {
        best.in_full = Some(Box::new(make(now, before, None, work, level.clone(), true)));
    }
    if hides && changed.is_some() {
        let own = make(now, before, changed, work, level, false);
        if own.request != best.request {
            best.in_change = Some(Box::new(own));
        }
    }
    best
}

fn make(
    now: &MapLevels,
    before: Option<&MapLevels>,
    changed: Option<&Changed>,
    work: &super::Work,
    level: Level,
    in_full: bool,
) -> Level {
    let open = level.open.as_ref();
    let Some(files) = Files::new(now, work, open, changed) else {
        return level;
    };
    let old = before.and_then(|before| Files::new(before, work, open, None));
    let (mut items, more, first) = files.rows(in_full);
    if let Some(old) = &old {
        rows::add_removed(&mut items, &files, old);
    }
    let mut around = files.around(&items);
    // The picture with each file has the same sides as the short one.
    let short = if first > 0 { first } else { items.len() };
    files.fit(&mut around, &items[..short]);
    around.left.extend(files.job_items(in_full));
    let mut inside = Inside {
        left: around.left,
        right: around.right,
        urls: files.url_count(),
        tables: 0,
        is_crate: files.is_crate,
        can_miss_urls: files.can_miss_urls(),
        is_go: files.is_go(),
        joins: files.joins,
        has_unread: files.has_unread(files.open),
        first,
    };
    let (mut found, mut old_pairs) = (Lines::default(), BTreeSet::new());
    let drawn: Drawn = [&items, &inside.left, &inside.right]
        .into_iter()
        .flat_map(|list| all_items(list))
        .map(|item| (item.part.clone(), item.look == Look::Frame))
        .collect();
    files.lines(&drawn, &mut found);
    let cards = files.card_lines(&drawn, &found);
    let (mut removed, mut old_cards) = (Lines::default(), Lines::default());
    if let Some(old) = &old {
        old.lines(&drawn, &mut removed);
        old.gone_job_lines(&files, &drawn, &mut removed);
        old_cards = old.card_lines(&drawn, &removed);
        old.one_line_for_jobs(&removed, &mut old_cards);
        let all = removed.pairs.keys().chain(old_cards.pairs.keys());
        old_pairs = all.cloned().collect();
    }
    words::requests(&files, &mut items, &mut inside, &found);
    let more_outside = More {
        count: found.hidden,
        changed: 0,
    };
    let mut lines: BTreeMap<(StableName, StableName), (LevelLine, LineLook)> = BTreeMap::new();
    let mut add = |own: Lines, levels: &MapLevels, gone: bool| {
        for (pair, line_of) in own.pairs {
            lines.entry(pair).or_insert_with_key(|pair| {
                let line = line(levels.index.map, pair, &line_of.behind, gone);
                (line, line_of.look)
            });
        }
    };
    let ends = found.pairs.keys().chain(removed.pairs.keys()).cloned();
    let ends: Vec<(StableName, StableName)> = ends.collect();
    let mut boxes = boxes(now, before, &items, &inside, &ends);
    // A line can start at the frame of an open crate: it is no box beside it.
    boxes.retain(|item| Some(&item.part) != open);
    for (own, cards, levels, gone) in [
        (found, cards, Some(now), false),
        (removed, old_cards, before, true),
    ] {
        if let Some(levels) = levels {
            add(own, levels, gone);
            add(cards, levels, gone);
        }
    }
    let (lines, looks): (Vec<LevelLine>, Vec<LineLook>) = lines.into_values().unzip();
    let mut facts = level.facts;
    facts.relations = shown_lines(&lines, &looks);
    let asks = |item: &Item| match jobs::is_frame(item) {
        true => item.items.len() + item.more.count,
        false => 1,
    };
    facts.outside = inside.left.iter().map(asks).sum::<usize>()
        + inside.right.len()
        + boxes
            .iter()
            .filter(|item| !item.removed && !drawn.contains_key(&item.part))
            .count();
    let (notes, lists) = files.notes(&drawn, &boxes);
    inside.tables = files.head_tables(&boxes, &notes);
    Level {
        boxes,
        lines,
        facts,
        more_outside,
        request: Some(Request {
            items,
            more,
            lines: looks,
            before: old_pairs,
            notes,
            lists,
            inside: Some(inside),
            repository: None,
        }),
        ..level
    }
}

/// The boxes of the picture, by part.
fn boxes(
    now: &MapLevels,
    before: Option<&MapLevels>,
    items: &[Item],
    inside: &Inside,
    lines: &[(StableName, StableName)],
) -> Vec<PictureBox> {
    let mut found: BTreeMap<StableName, PictureBox> = BTreeMap::new();
    let bands = [
        (items, Band::Code),
        (&inside.left, Band::UsesLevel),
        (&inside.right, Band::UsedByLevel),
    ];
    for (list, band) in bands {
        for item in all_items(list)
            .into_iter()
            .filter(|item| !jobs::is_frame(item))
        {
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
    for name in lines.iter().flat_map(|(from, to)| [from, to]) {
        let part = |levels: &MapLevels| {
            let at = levels.index.find(name)?;
            (!levels.index.is_folder(at)).then(|| levels.index.part(at).role)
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
pub(super) fn row(part: &StableName, name: String, text: Option<String>) -> Item {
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
