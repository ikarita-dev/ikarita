//! The level of an App with a flow (33c): its boxes, and the lines between
//! them. A line that several boxes share shows one time; the real pairs of
//! the boxes are quiet lines.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{FactKind, Found, Map, Relation, Role, StableName};

use super::ends::find;
use super::outside::{notes, service_word, sql_store, table_words};
use super::{Flow, FlowBox, FlowPicture, folder_box};
use crate::build::CoreMap;
use crate::levels::{Band, Level, LevelLine, PictureBox, RelationKey};
use crate::request::{Changed, LineLook, More, choose_rows, names_type};

pub(super) type Pair = (StableName, StableName);

/// Gives each level of an App with a flow its picture. The levels with
/// `changed` also have the picture of the view Change when the pages hide a
/// changed folder or file (D794).
pub(crate) fn with_flows(
    mut levels: Vec<Level>,
    now: &CoreMap,
    before: Option<&Map>,
    changed: Option<&Changed>,
) -> Vec<Level> {
    for flow in &now.flows {
        // One App has one picture: the one of its request stays (33a).
        let Some(level) = levels
            .iter_mut()
            .find(|level| level.open.as_ref() == Some(&flow.app) && level.request.is_none())
        else {
            continue;
        };
        let maker = Maker { flow, now, before };
        let mut plain = maker.level(level, None);
        let other = changed.map(|_| maker.level(level, changed));
        let other = other.filter(|other| other.flow != plain.flow);
        plain.in_full = in_full(other.as_ref().unwrap_or(&plain)).map(Box::new);
        plain.in_change = other.map(Box::new);
        *level = plain;
    }
    levels
}

/// The same picture with each helper, when it hides some.
fn in_full(level: &Level) -> Option<Level> {
    let flow = level.flow.as_ref().filter(|flow| !flow.hidden.is_empty())?;
    Some(Level {
        flow: Some(FlowPicture {
            hidden: BTreeSet::new(),
            more_helpers: More::default(),
            ..flow.clone()
        }),
        ..level.clone()
    })
}

/// One line in the work.
#[derive(Default)]
struct Line<'m> {
    behind: Vec<&'m Relation>,
    look: Option<LineLook>,
    /// False for a line that the relations of the map do not have.
    known: bool,
    removed: bool,
}

pub(super) struct Maker<'a> {
    pub flow: &'a Flow,
    pub now: &'a CoreMap,
    pub before: Option<&'a Map>,
}

impl<'a> Maker<'a> {
    fn level(&self, level: &Level, changed: Option<&Changed>) -> Level {
        let (flow, map) = (self.flow, &self.now.map);
        let source = folder_box(&flow.source);
        let mut boxes = flow.boxes.clone();
        boxes.extend(self.removed());
        let mut lines: BTreeMap<Pair, Line> = BTreeMap::new();
        for (pair, behind) in self.pairs(map, &source) {
            lines.insert(
                pair,
                Line {
                    behind,
                    known: true,
                    ..Line::default()
                },
            );
        }
        let mut old: BTreeSet<Pair> = BTreeSet::new();
        for (pair, behind) in self
            .before
            .map(|before| self.pairs(before, &source))
            .unwrap_or_default()
        {
            old.insert(pair.clone());
            lines.entry(pair).or_insert(Line {
                behind,
                known: true,
                removed: true,
                look: None,
            });
        }
        for pair in &flow.asks {
            lines
                .entry(pair.clone())
                .and_modify(|line| line.removed = false)
                .or_default();
        }
        // A new or removed line shows only when both its ends have a box.
        let is_new = |pair: &Pair| self.before.is_some() && !old.contains(pair);
        let ends: BTreeSet<StableName> = lines
            .iter()
            .filter(|(pair, line)| line.known && (line.removed || is_new(pair)))
            .flat_map(|((from, to), _)| [from.clone(), to.clone()])
            .collect();
        let pages = flow.pages.as_ref().map(|pages| folder_box(&pages.path));
        self.shown(&mut lines, &boxes, &source, pages.as_ref());
        old.extend(
            lines
                .iter()
                .filter(|(_, line)| !line.known)
                .map(|(pair, _)| pair.clone()),
        );

        let mut all: Vec<PictureBox> = boxes
            .iter()
            .map(|item| (&item.part, item.removed))
            .chain([(&source, false)])
            .chain(pages.iter().map(|name| (name, false)))
            .chain(flow.browsers.iter().map(|browser| (&browser.part, false)))
            .map(|(part, removed)| PictureBox {
                part: part.clone(),
                band: Band::Code,
                removed,
                outside: false,
            })
            .collect();
        let inside: BTreeSet<&StableName> = all.iter().map(|item| &item.part).collect();
        let mut outside: BTreeMap<&StableName, Band> = BTreeMap::new();
        for (from, to) in lines.keys() {
            for (end, band) in [(from, Band::UsesLevel), (to, Band::UsedByLevel)] {
                if !inside.contains(end) {
                    outside.entry(end).or_insert(band);
                }
            }
        }
        let outside: Vec<PictureBox> = outside
            .into_iter()
            .filter_map(|(name, band)| {
                let here = find(map, name);
                let part = here.or_else(|| find(self.before?, name))?;
                Some(PictureBox {
                    part: name.clone(),
                    band: if part.role == Role::Data {
                        Band::Store
                    } else {
                        band
                    },
                    removed: here.is_none(),
                    outside: part.role == Role::Outside,
                })
            })
            .collect();
        let mut facts = level.facts;
        facts.outside = outside.iter().filter(|item| !item.removed).count();
        let names: Vec<StableName> = outside.iter().map(|item| item.part.clone()).collect();
        let notes = notes(map, &names, table_words(flow.tables, flow.all_tables));
        all.extend(outside);
        all.sort_by(|a, b| a.part.cmp(&b.part));
        let is_quiet = |line: &Line| line.look.as_ref().is_none_or(|look| look.quiet);
        facts.relations = lines
            .values()
            .filter(|line| !line.removed && !is_quiet(line))
            .count();
        let mut looks = Vec::new();
        let mut made = Vec::new();
        for ((from, to), line) in lines {
            looks.push(line.look.clone().unwrap_or(LineLook {
                word: None,
                quiet: true,
            }));
            made.push(level_line(from, to, &line));
        }
        let (hidden, more_helpers) = super::more::hidden(flow, &boxes, changed, &ends);
        let mut pages = flow.pages.clone();
        let more = pages
            .as_mut()
            .map(|pages| choose_rows(&mut pages.rows, &pages.path, changed));
        Level {
            boxes: all,
            lines: made,
            facts,
            flow: Some(FlowPicture {
                source: flow.source.clone(),
                name: flow.name.clone(),
                held: flow.held.clone(),
                files: flow.files,
                boxes,
                pages,
                more: more.unwrap_or_default(),
                hidden,
                more_helpers,
                browsers: flow.browsers.clone(),
                notes,
                lines: looks,
                tops: flow.tops.clone(),
                summary: flow.summary.clone(),
                before: old,
            }),
            ..level.clone()
        }
    }

    /// The lines that show at rest (33c, "The lines").
    fn shown<'m>(
        &self,
        lines: &mut BTreeMap<Pair, Line<'m>>,
        boxes: &[FlowBox],
        source: &StableName,
        pages: Option<&StableName>,
    ) where
        'a: 'm,
    {
        let shown = |word: Option<&str>| {
            Some(LineLook {
                word: word.map(str::to_owned),
                quiet: false,
            })
        };
        if let Some(pages) = pages {
            lines
                .entry((source.clone(), pages.clone()))
                .or_default()
                .look = shown(Some("shows"));
        }
        for (number, browser) in self.flow.browsers.iter().enumerate() {
            // Only the first one is under the pages.
            let (from, word) = match (pages, &browser.loads) {
                (Some(pages), Some(loads)) if number == 0 => (pages, loads.as_str()),
                _ => (source, "serves"),
            };
            lines
                .entry((from.clone(), browser.part.clone()))
                .or_default()
                .look = shown(Some(word));
        }
        // The boxes outside the App, each with the lines to it.
        let is_ours = |name: &StableName| {
            name == source
                || boxes.iter().any(|item| item.part == *name)
                || Some(name) == pages
                || self.flow.browsers.iter().any(|own| own.part == *name)
        };
        let mut ends: BTreeMap<StableName, Vec<Pair>> = BTreeMap::new();
        for (from, to) in lines.keys() {
            for end in [from, to] {
                if !is_ours(end) {
                    ends.entry(end.clone())
                        .or_default()
                        .push((from.clone(), to.clone()));
                }
            }
        }
        let store = sql_store(&self.now.map, ends.keys());
        let store = store.as_ref();
        let is_type = |found: &Found| names_type(&self.flow.types, found);
        for (end, pairs) in ends {
            let Some(part) = find(&self.now.map, &end).or_else(|| find(self.before?, &end)) else {
                continue;
            };
            let caller = |pair: &&Pair| {
                let own = boxes.iter().find(|item| item.part == pair.0)?;
                let behind = lines[*pair].behind.iter();
                let asks = behind.filter(|own| !own.found.iter().all(|own| is_type(own)));
                Some(asks.count()).filter(|asks| own.calls && !lines[*pair].removed && *asks > 0)
            };
            let caller = pairs
                .iter()
                .filter(|pair| caller(pair).is_some())
                .max_by_key(|pair| caller(pair));
            if let (Role::Outside, Some(pair)) = (part.role, caller.cloned()) {
                let mail = lines[&pair]
                    .behind
                    .iter()
                    .flat_map(|own| &own.found)
                    .any(|own| own.fact == FactKind::SendsMail);
                let word = if mail {
                    Some("sends e-mails")
                } else {
                    service_word(&part.word)
                };
                if let Some(line) = lines.get_mut(&pair) {
                    line.look = shown(word);
                }
                continue;
            }
            // The frame has the one line of all its boxes (D833).
            let used = pairs.iter().any(|(_, to)| *to == end);
            let removed = pairs.iter().all(|pair| lines[pair].removed);
            let behind: Vec<&Relation> = pairs
                .iter()
                .filter(|pair| lines[*pair].removed == removed)
                .flat_map(|pair| lines[pair].behind.clone())
                .collect();
            let pair = if used {
                (source.clone(), end.clone())
            } else {
                (end.clone(), source.clone())
            };
            let line = lines.entry(pair).or_default();
            line.behind = behind;
            line.removed = removed;
            line.look = shown(
                self.flow
                    .store_word
                    .as_deref()
                    .filter(|_| store == Some(&end)),
            );
        }
    }
}

fn level_line(from: StableName, to: StableName, line: &Line) -> LevelLine {
    let direct = line
        .behind
        .iter()
        .find(|own| own.from == from && own.to == to);
    LevelLine {
        removed: line.removed,
        // A line with no relation comes from the steps of the requests.
        exact: line.behind.is_empty() || line.behind.iter().any(|own| own.exact),
        inside_count: line.behind.len() - usize::from(direct.is_some()),
        direct: direct.map(|own| (*own).clone()),
        behind: line
            .behind
            .iter()
            .map(|own| RelationKey {
                from: own.from.clone(),
                to: own.to.clone(),
            })
            .collect(),
        from,
        to,
    }
}
