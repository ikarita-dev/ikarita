//! The level of an App with a request (33b, "The core"): the boxes of the
//! open folders in place of the parts directly in the App, and the lines
//! between them.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use ikarita_model::{FactKind, Map, Relation, Role, StableName, Station};

use super::changed::{Changed, More};
use super::inside::with_inside;
use super::items::{Builder, Cut};
use super::layout::{Layout, has_two_columns};
use super::lines::{Boxes, Pairs};
use super::outside;
use super::work::{Below, Work};
use super::{Item, LineLook, Request, all_items, alone, data, folders, libraries, work};
use crate::addresses;
use crate::levels::{Band, Index, Level, LevelLine, MapLevels, PictureBox, RelationKey};

/// The most items of a frame (33a), then fewer until the picture is
/// readable in a window of 1440 × 900 at 80 % (33b).
const MOST: [usize; 5] = [12, 10, 8, 6, 4];
const WIDTH: i32 = 1460;
const HEIGHT: i32 = 930;
/// The same with a folder that is its own routes: its rows are the URLs, so
/// the picture has them at 75 %.
const HEIGHT_OF_TREE: i32 = 1010;
/// The most for a picture with the open folder of the helpers: a higher one
/// is at less than 60 %, so the folder stays one box.
const HEIGHT_OF_OPENED: i32 = 1300;

/// The level as the picture of a request, when its open part is an App with
/// a way in and an answer; else the level as it is.
///
/// With `changed`, the level also has its picture of the view Change when a
/// full frame hides something that changed (33a): the same boxes, and the
/// changed ones in the place of the last ones with no change.
pub(crate) fn with_request(
    now: &MapLevels,
    before: Option<&MapLevels>,
    changed: Option<&Changed>,
    work: &Work,
    level: Level,
) -> Level {
    let Some(app) = level.open.clone() else {
        return level;
    };
    let index = &now.index;
    let Some(at) = index
        .find(&app)
        .filter(|&at| !index.is_folder(at) && index.part(at).role == Role::App)
    else {
        return with_inside(now, before, changed, work, level);
    };
    let builder = Builder {
        now: index,
        before: before.map(|before| &before.index),
        callers: callers(index.map),
        shown: shown(index.map),
    };
    if !builder.has_request(at) {
        return with_inside(now, before, changed, work, level);
    }
    let mut all = builder.items(at);
    folders::show_callers(&mut all, index);
    let closed = all.clone();
    let opens = work::open(&mut all, index, work);
    let old = before.map(|before| &before.index);
    let uses = alone::uses(index.map, &app);
    let old = old.map(|old| (old, alone::uses(old.map, &app)));
    let old = old.as_ref().map(|(old, uses)| (*old, uses));
    let cut = |all: &[Item], (beside, most), changed| {
        let mut items = all.to_vec();
        let cut = Cut {
            most,
            beside,
            changed,
        };
        let more = cut.top(&mut items);
        (items, more)
    };
    // The picture with the most items that is readable, or else the last one:
    // with its cut and its height.
    let fit = |all: &[Item]| {
        // The folders beside the pages leave last: the data goes there (33f).
        let has_two = all_items(all)
            .iter()
            .any(|item| has_two_columns(&item.items));
        let tries: Vec<(usize, usize)> = if has_two {
            let of = |beside: usize| MOST.map(|most| (beside, most));
            MOST.into_iter().flat_map(of).collect()
        } else {
            MOST.map(|most| (most, most)).to_vec()
        };
        let has_whole = all_items(all).iter().any(|item| item.whole);
        let mut best = level.clone();
        let mut chosen = tries[0];
        let mut tall = 0;
        for most in tries {
            chosen = most;
            let (items, more) = cut(all, most, None);
            best = make((index, &uses), old, level.clone(), items, more);
            let Some(request) = &best.request else {
                break;
            };
            let layout = Layout::new(&app, &request.items, more, 0, 0);
            let frame = layout.frame;
            let notes = data::notes_of(index.map, index.part(at), &best.boxes, 0);
            let lines = best.lines.iter().map(|line| (&line.from, &line.to));
            let below = Below::of(&layout, &lines.collect::<Vec<_>>(), &best.boxes);
            let below = work::height(below.as_ref(), &best.boxes, &frame, &notes);
            tall = frame.height + below + outside::ABOVE;
            let height = if has_whole { HEIGHT_OF_TREE } else { HEIGHT };
            if frame.width + outside::SIDES <= WIDTH && tall <= height {
                break;
            }
        }
        (best, chosen, tall)
    };
    let (mut best, mut chosen, tall) = fit(&all);
    if opens && tall > HEIGHT_OF_OPENED {
        all = closed;
        (best, chosen, _) = fit(&all);
    }
    if changed.is_some() {
        let (items, more) = cut(&all, chosen, changed);
        let shown = best.request.as_ref();
        if shown.is_some_and(|shown| shown.items != items || shown.more != more) {
            best.in_change = Some(Box::new(make((index, &uses), old, level, items, more)));
        }
    }
    best
}

/// The parts that call an outside service with a name, or that send e-mails:
/// a web address says less than a folder of the App. In an App whose folders
/// are its routes, also the ones that read a content folder: no folder name
/// says it there (33g).
fn callers(map: &Map) -> HashSet<&StableName> {
    let whole = [Station::WayIn, Station::Answer, Station::Page];
    let has_whole = map.parts.iter().any(|part| part.stations == whole);
    let is_content = |name: &StableName| {
        let found = map.parts.binary_search_by(|part| part.name.cmp(name));
        found.is_ok_and(|at| map.parts[at].role == Role::Data && map.parts[at].is_folder_part())
    };
    let is_service = |name: &StableName| {
        let found = map.parts.binary_search_by(|part| part.name.cmp(name));
        found.is_ok_and(|at| {
            let part = &map.parts[at];
            part.role == Role::Outside && part.kind.as_str() != addresses::KIND
        })
    };
    let sends = |relation: &Relation| {
        let mut found = relation.found.iter();
        found.any(|found| found.fact == FactKind::SendsMail)
    };
    let calls = map
        .relations
        .iter()
        .filter(|r| is_service(&r.to) || sends(r) || has_whole && is_content(&r.to));
    calls.map(|relation| &relation.from).collect()
}

/// The number of the lines of now that the picture shows with no click.
pub(super) fn shown_lines(lines: &[LevelLine], looks: &[LineLook]) -> usize {
    let all = lines.iter().zip(looks);
    all.filter(|(line, look)| !line.removed && !look.quiet)
        .count()
}

/// The pages that the code shows; an e-mail has a relation of its own.
fn shown(map: &Map) -> HashSet<&StableName> {
    let shows = |relation: &&Relation| {
        let mut found = relation.found.iter();
        found.any(|found| found.fact == FactKind::ShowsPage)
    };
    let shown = map.relations.iter().filter(shows);
    shown.map(|relation| &relation.to).collect()
}

/// The level of the maps, each with the services and the stores of the App.
fn make(
    (index, uses): (&Index, &alone::Uses),
    before: Option<(&Index, &alone::Uses)>,
    level: Level,
    items: Vec<Item>,
    more: More,
) -> Level {
    let app = level
        .open
        .clone()
        .unwrap_or_else(|| StableName::from_text(""));
    let boxes = Boxes::new(&app, &items);
    let with_libraries = |index: &Index, own: Pairs, all: &Pairs| {
        let needed = libraries::needed(&boxes, &own, all);
        let mut pairs = own;
        pairs.extend(needed.clone());
        let mut looks = boxes.looks(index.map, &pairs);
        libraries::show_one(&pairs, &needed, &mut looks);
        work::show_lines(&boxes, index.map, &pairs, &mut looks);
        (pairs, looks)
    };
    let own = boxes.pairs(index, uses);
    let libraries = libraries::all(&boxes, index, uses, &own);
    let (pairs, looks) = with_libraries(index, own, &libraries);
    let mut lines: BTreeMap<(StableName, StableName), (LevelLine, LineLook)> = BTreeMap::new();
    let mut add = |map: &Map, pairs: Pairs, looks: Vec<LineLook>, removed: bool| {
        for ((pair, behind), look) in pairs.into_iter().zip(looks) {
            lines
                .entry(pair)
                .or_insert_with_key(|pair| (line(map, pair, &behind, removed), look));
        }
    };
    add(index.map, pairs, looks, false);
    let mut old = BTreeSet::new();
    if let Some((before, uses)) = before {
        let own = boxes.pairs(before, uses);
        let all = libraries::all(&boxes, before, uses, &own);
        old = own.keys().chain(all.keys()).cloned().collect();
        // A library that still calls the service did not change.
        let gone = all.into_iter();
        let gone = gone.filter(|(pair, _)| !libraries.contains_key(pair));
        let (pairs, looks) = with_libraries(before, own, &gone.collect());
        add(before.map, pairs, looks, true);
    }
    // The boxes outside the App: the ends that are no item.
    let mut outside: BTreeMap<StableName, PictureBox> = BTreeMap::new();
    let mut outside_now = 0;
    let is_item = |name: &StableName| boxes.items.contains_key(name);
    let ends = lines.values().flat_map(|(line, _)| {
        // The App uses a library with a line of its own.
        let from = is_item(&line.from) || is_item(&line.to);
        let from = from.then_some((&line.from, Band::UsesLevel));
        from.into_iter().chain([(&line.to, Band::UsedByLevel)])
    });
    // A service that only the App itself names has its box, with no line.
    let old_uses = before.iter().flat_map(|(_, uses)| *uses);
    let named = uses.iter().chain(old_uses);
    let named = named.map(|(_, relation)| (&relation.to, Band::UsedByLevel));
    for (end, band) in ends.chain(named) {
        if boxes.items.contains_key(end) || outside.contains_key(end) {
            continue;
        }
        let in_now = index.find(end);
        let part = match in_now {
            Some(at) => index.part(at),
            None => match before.and_then(|(before, _)| Some(before.part(before.find(end)?))) {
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
    facts.relations = shown_lines(&lines, &looks);
    Level {
        boxes: all,
        lines,
        facts,
        request: Some(Request {
            items,
            more,
            lines: looks,
            before: old,
            notes: BTreeMap::new(),
            lists: BTreeMap::new(),
            inside: None,
            repository: None,
        }),
        ..level
    }
}

pub(super) fn line(
    map: &Map,
    pair: &(StableName, StableName),
    behind: &[usize],
    removed: bool,
) -> LevelLine {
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
        // A line with no relation comes from the steps of the requests.
        exact: relations.is_empty() || relations.iter().any(|relation| relation.exact),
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
