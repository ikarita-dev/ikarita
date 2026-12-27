//! The pictures of one level in a snapshot (14a, "The levels"): the one of now, the one of the view Change and the ones with each helper. Each value is there one time.

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

use ikarita_core::{BoxPlace, FramePlace, Level, LevelFacts, LevelLine, LevelPlaces, LinePlace};
use ikarita_model::{Map, StableName};

use super::route::short;
use crate::places_json::request::{ArrowLine, FlowData, GroupData, QuietData, RowData, WordData};
use crate::places_json::{HeadData, Number, SnapshotBox, SnapshotPath};

/// A level with its places.
pub(super) type Own<'a> = (&'a Level, &'a LevelPlaces);

/// A part of now is its number in `now.parts`; each other name is its text.
#[derive(Serialize)]
#[serde(untagged)]
pub(super) enum Name<'a> {
    Number(usize),
    Text(&'a StableName),
}

impl<'a> Name<'a> {
    fn of(name: &'a StableName, now: &Map) -> Self {
        let at = now.parts.binary_search_by(|part| part.name.cmp(name));
        at.map_or(Name::Text(name), Name::Number)
    }
}

/// The frame with one height.
#[derive(Serialize)]
struct Frame {
    x: Number,
    y: Number,
    width: Number,
    height: Number,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Facts {
    parts: usize,
    relations: usize,
    outside: usize,
    no_description: usize,
}

/// A line that is in the list already, with its number there.
type KnownLine<'a> = (usize, &'a LinePlace, &'a LevelLine);

/// A box that an earlier picture has, a box that only moves, or a new one.
#[derive(Serialize)]
#[serde(untagged)]
enum BoxEntry<'a> {
    Known(usize),
    Moved(usize, Number, Number),
    Whole(Box<SnapshotBox<'a, Name<'a>>>),
}

/// `[from, to, direct, insideCount, kind, path?, x?, y?, word?]`: `kind` is the
/// direction of the arrow (0 up, 1 right, 2 down, 3 left), with 4 for a
/// quiet line, 8 for a removed one and 16 for an approximate one.
#[derive(Serialize)]
#[serde(untagged)]
enum LineEntry<'a> {
    Known(usize),
    NotDrawn(Name<'a>, Name<'a>, Option<usize>, usize, u8),
    Drawn(
        Name<'a>,
        Name<'a>,
        Option<usize>,
        usize,
        u8,
        String,
        Number,
        Number,
    ),
    #[rustfmt::skip]
    WithWord(Name<'a>, Name<'a>, Option<usize>, usize, u8, String, Number, Number, WordData<'a>),
}

/// The values of a picture. In each one after the first, a value that is
/// the same as in the first one is not there.
#[derive(Serialize)]
pub(super) struct Picture<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    width: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    height: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    frame: Option<Option<Frame>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    head: Option<Option<HeadData<'a>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<Vec<SnapshotPath<'a>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    contains: Option<Option<&'a str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parts: Option<Vec<Name<'a>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    facts: Option<Facts>,
    #[serde(skip_serializing_if = "Option::is_none")]
    boxes: Option<Vec<BoxEntry<'a>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lines: Option<Vec<LineEntry<'a>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rows: Option<Vec<RowData<'a>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    request: Option<Option<ArrowLine<'a>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    groups: Option<Vec<GroupData<'a>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    quiet: Option<Option<QuietData<'a>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    flow: Option<Option<FlowData<'a>>>,
}

fn frame_of(frame: &FramePlace) -> Frame {
    Frame {
        x: Number(frame.x),
        y: Number(frame.y),
        width: Number(frame.width),
        height: Number(frame.height),
    }
}

fn facts_of(facts: LevelFacts) -> Facts {
    Facts {
        parts: facts.parts,
        relations: facts.relations,
        outside: facts.outside,
        no_description: facts.no_description,
    }
}

/// The boxes and the lines that the pictures of one level have until now.
pub(super) struct Writer<'a> {
    now: &'a Map,
    boxes: HashMap<&'a StableName, Vec<(usize, &'a BoxPlace)>>,
    box_count: usize,
    lines: HashMap<(&'a StableName, &'a StableName), Vec<KnownLine<'a>>>,
    line_count: usize,
}

impl<'a> Writer<'a> {
    pub(super) fn new(now: &'a Map) -> Self {
        Writer {
            now,
            boxes: HashMap::new(),
            box_count: 0,
            lines: HashMap::new(),
            line_count: 0,
        }
    }

    /// The picture, with only what `first` does not have.
    pub(super) fn picture(&mut self, own: Own<'a>, first: Option<Own>) -> Picture<'a> {
        let (level, placed) = own;
        let old = first.map(|(_, placed)| placed);
        let is_new = |same: &dyn Fn(&LevelPlaces) -> bool| !old.is_some_and(same);
        let same_level = |same: &dyn Fn(&Level) -> bool| !first.is_some_and(|(own, _)| same(own));
        let name = |name: &'a StableName| Name::of(name, self.now);
        // The first picture has no key for what it does not have.
        let has = |is_there: bool| first.is_some() || is_there;
        Picture {
            width: is_new(&|own| own.width == placed.width).then_some(placed.width),
            height: is_new(&|own| own.height == placed.height).then_some(placed.height),
            frame: is_new(&|own| own.frame == placed.frame)
                .then(|| placed.frame.as_ref().map(frame_of)),
            head: is_new(&|own| own.head == placed.head)
                .then(|| placed.head.as_ref().map(HeadData::of)),
            path: is_new(&|own| own.path == placed.path)
                .then(|| placed.path.iter().map(SnapshotPath::of).collect()),
            contains: is_new(&|own| own.contains == placed.contains)
                .then_some(placed.contains.as_deref()),
            parts: same_level(&|own| own.parts == level.parts)
                .then(|| level.parts.iter().map(name).collect()),
            facts: same_level(&|own| own.facts == level.facts).then(|| facts_of(level.facts)),
            rows: (has(!placed.rows.is_empty()) && is_new(&|own| own.rows == placed.rows))
                .then(|| placed.rows.iter().map(RowData::of).collect()),
            request: (has(placed.request.is_some())
                && is_new(&|own| own.request == placed.request))
            .then(|| placed.request.as_ref().map(ArrowLine::of)),
            groups: (has(!placed.groups.is_empty()) && is_new(&|own| own.groups == placed.groups))
                .then(|| placed.groups.iter().map(GroupData::of).collect()),
            quiet: (has(placed.quiet.is_some()) && is_new(&|own| own.quiet == placed.quiet))
                .then(|| placed.quiet.as_ref().map(QuietData::of)),
            flow: (has(placed.flow.is_some()) && is_new(&|own| own.flow == placed.flow))
                .then(|| placed.flow.as_ref().map(FlowData::of)),
            boxes: Some(placed.boxes.iter().map(|item| self.box_of(item)).collect()),
            lines: Some(self.lines_of(level, placed)),
        }
    }

    fn box_of(&mut self, item: &'a BoxPlace) -> BoxEntry<'a> {
        let same = |old: &BoxPlace| {
            let (x, y, row, change_only) = (item.x, item.y, item.row, item.change_only);
            BoxPlace {
                x,
                y,
                row,
                change_only,
                ..old.clone()
            } == *item
        };
        let known = self.boxes.entry(&item.part).or_default();
        let old = known.iter().find(|(_, old)| same(old));
        let at = old.map(|(at, _)| *at);
        let place = |own: &&(usize, &BoxPlace)| (own.1.x, own.1.y) == (item.x, item.y);
        let here = known.iter().filter(|(_, old)| same(old)).find(place);
        if let Some((at, _)) = here {
            return BoxEntry::Known(*at);
        }
        known.push((self.box_count, item));
        self.box_count += 1;
        match at {
            Some(at) => BoxEntry::Moved(at, Number(item.x), Number(item.y)),
            None => BoxEntry::Whole(Box::new(SnapshotBox::of(
                item,
                Name::of(&item.part, self.now),
            ))),
        }
    }

    fn lines_of(&mut self, level: &'a Level, placed: &'a LevelPlaces) -> Vec<LineEntry<'a>> {
        let facts: BTreeMap<_, _> = level
            .lines
            .iter()
            .map(|line| ((&line.from, &line.to), line))
            .collect();
        placed
            .lines
            .iter()
            .filter_map(|line| Some(self.line_of(line, facts.get(&(&line.from, &line.to))?)))
            .collect()
    }

    fn line_of(&mut self, line: &'a LinePlace, facts: &'a LevelLine) -> LineEntry<'a> {
        let known = self.lines.entry((&line.from, &line.to)).or_default();
        let same = |(_, old, own): &&(usize, &LinePlace, &LevelLine)| {
            *old == line
                && (own.exact, own.inside_count, &own.direct)
                    == (facts.exact, facts.inside_count, &facts.direct)
        };
        if let Some((at, _, _)) = known.iter().find(same) {
            return LineEntry::Known(*at);
        }
        known.push((self.line_count, line, facts));
        self.line_count += 1;
        let (from, to) = (Name::of(&line.from, self.now), Name::of(&line.to, self.now));
        // A removed line has its relations in the compared map, which the
        // snapshot does not hold: no index (14a).
        let direct = facts.direct.as_ref().filter(|_| !line.removed);
        let direct = direct.and_then(|own| index_of(self.now, &own.from, &own.to));
        let inside = facts.inside_count;
        let mut kind = match line.arrow.direction.as_str() {
            "up" => 0,
            "right" => 1,
            "down" => 2,
            _ => 3,
        };
        for (is, bit) in [(line.quiet, 4), (line.removed, 8), (!facts.exact, 16)] {
            kind |= if is { bit } else { 0 };
        }
        let (x, y) = (Number(line.arrow.x), Number(line.arrow.y));
        let path = short(&line.path);
        match &line.word {
            Some(word) => {
                let word = WordData::of(word);
                LineEntry::WithWord(from, to, direct, inside, kind, path, x, y, word)
            }
            None if path.is_empty() => LineEntry::NotDrawn(from, to, direct, inside, kind),
            None => LineEntry::Drawn(from, to, direct, inside, kind, path, x, y),
        }
    }
}

/// The index of the relation (from, to) in `now.relations` (14a):
/// `relations` is sorted by `from`, then `to` (02c), and has at most one
/// relation for each pair. The direct relation of a line of now is a
/// relation of now, because the core makes the lines of now from it.
fn index_of(now: &Map, from: &StableName, to: &StableName) -> Option<usize> {
    let found = now
        .relations
        .binary_search_by(|relation| (&relation.from, &relation.to).cmp(&(from, to)))
        .ok();
    debug_assert!(found.is_some(), "a relation of a line of now is in now");
    found
}
