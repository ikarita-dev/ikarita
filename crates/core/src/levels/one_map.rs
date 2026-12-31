//! The levels of one map, and one level of now with the compared map
//! (07b, "With a compared map").

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{Map, Role, StableName};

use super::folders::Folders;
use super::index::Index;
use super::lines::{Lines, boxes, lines_by_level};
use super::{Level, LevelFacts, LevelLine, PictureBox, RelationKey};
use crate::flow::Flow;
use crate::request::{More, is_folder};

/// The tree of one map and the lines of each of its levels.
pub(crate) struct MapLevels<'a> {
    pub index: Index<'a>,
    lines: HashMap<Option<usize>, Lines>,
    /// The numbers of the relations with an end at each part; none with no
    /// folders.
    pub near: Vec<Vec<usize>>,
    /// The two ends of each relation; none with no folders.
    pub ends: Vec<Option<(usize, usize)>>,
    /// The part of each file, by its path; none with no folders.
    pub files: HashMap<&'a str, usize>,
    /// The same for the modules of Rust, which can have other ones in them.
    pub modules: HashMap<&'a str, usize>,
}

/// No line: the lines of a level that has none.
static NO_LINES: Lines = BTreeMap::new();

impl<'a> MapLevels<'a> {
    /// The levels of a map; with the folders of the map of now, also the
    /// picture of each folder (20a).
    pub(crate) fn new(map: &'a Map, folders: Option<&'a Folders>) -> Self {
        let index = Index::with_folders(map, folders);
        let lines = lines_by_level(&index);
        let mut near = vec![Vec::new(); index.len()];
        let mut ends = Vec::new();
        for (number, relation) in map.relations.iter().enumerate() {
            if folders.is_none() {
                break;
            }
            let both = [&relation.from, &relation.to].map(|name| index.find(name));
            for at in both.into_iter().flatten() {
                near[at].push(number);
            }
            ends.push(both[0].zip(both[1]));
        }
        let (mut files, mut modules) = (HashMap::new(), HashMap::new());
        for (at, part) in map.parts.iter().enumerate().filter(|_| folders.is_some()) {
            if part.role == Role::Inside && !is_folder(part) {
                files.entry(part.code.path.as_str()).or_insert(at);
            }
            let is_module = part.name.as_str().starts_with("module:") || part.word == "crate";
            if part.span.is_none() && is_module {
                modules.entry(part.code.path.as_str()).or_insert(at);
            }
        }
        MapLevels {
            index,
            lines,
            near,
            ends,
            files,
            modules,
        }
    }

    /// The lines of the level of `open`.
    pub(crate) fn lines(&self, open: Option<usize>) -> &Lines {
        self.lines.get(&open).unwrap_or(&NO_LINES)
    }

    /// The number of the open part of a level in this map, when the level
    /// is a level of this map: `Some(None)` for level 1.
    pub(crate) fn level_of(&self, open: Option<&StableName>) -> Option<Option<usize>> {
        match open {
            None => Some(None),
            Some(name) => {
                let at = self.index.find(name)?;
                self.index.has_level(at).then_some(Some(at))
            }
        }
    }

    /// The open part of each level of now, in the order of 07b: level 1,
    /// then by stable name. With a compared map, also each part of now
    /// that has parts inside only in the compared map, and each App with a
    /// flow (33c), whose files are the boxes of its picture.
    pub(crate) fn opens(
        &self,
        before: Option<&MapLevels>,
        flows: &[Flow],
    ) -> Vec<Option<StableName>> {
        let index = &self.index;
        let mut opens: BTreeSet<&StableName> = (0..index.len())
            .filter(|&at| index.has_level(at))
            .map(|at| index.name(at))
            .chain(flows.iter().map(|flow| &flow.app))
            .collect();
        if let Some(before) = before {
            for at in 0..before.index.len() {
                let name = before.index.name(at);
                if before.index.has_level(at) && index.find(name).is_some() {
                    opens.insert(name);
                }
            }
        }
        std::iter::once(None)
            .chain(opens.into_iter().map(|name| Some(name.clone())))
            .collect()
    }

    /// The lines of a level of this map, with their fields (07b, "The
    /// lines of a level").
    fn level_lines(&self, open: Option<usize>, removed: bool) -> Vec<LevelLine> {
        let relations = &self.index.map.relations;
        self.lines(open)
            .iter()
            .map(|(&(from, to), behind)| {
                let from = self.index.name(from);
                let to = self.index.name(to);
                let direct = behind
                    .iter()
                    .map(|&number| &relations[number])
                    .find(|relation| &relation.from == from && &relation.to == to)
                    .cloned();
                LevelLine {
                    from: from.clone(),
                    to: to.clone(),
                    removed,
                    exact: behind.iter().any(|&number| relations[number].exact),
                    inside_count: behind.len() - usize::from(direct.is_some()),
                    direct,
                    behind: behind
                        .iter()
                        .map(|&number| RelationKey {
                            from: relations[number].from.clone(),
                            to: relations[number].to.clone(),
                        })
                        .collect(),
                }
            })
            .collect()
    }
}

/// The first level with no folder: each App has its box.
pub(crate) fn first_level(now: &MapLevels, before: Option<&MapLevels>) -> Level {
    level(now, before, None)
}

/// One level of now, with the boxes and lines that only the compared map
/// has (07b, "With a compared map").
pub(crate) fn level(
    now: &MapLevels,
    before: Option<&MapLevels>,
    open: Option<StableName>,
) -> Level {
    let index = &now.index;
    // The open part is always a part of now.
    let now_open = open.as_ref().and_then(|name| index.find(name));
    let now_lines = now.lines(now_open);
    let now_boxes = boxes(index, now_open, now_lines);
    let mut parts: Vec<StableName> = index
        .inside(now_open)
        .iter()
        .map(|&at| index.name(at).clone())
        .collect();
    parts.sort();
    let facts = LevelFacts {
        parts: parts.len(),
        relations: now_lines.len(),
        outside: now_boxes
            .iter()
            .filter(|(_, band)| band.is_outside())
            .count(),
        no_description: index
            .inside(now_open)
            .iter()
            .filter(|&&at| !index.is_folder(at))
            .map(|&at| index.part(at))
            .filter(|part| part.needs_description() && part.description.is_none())
            .count(),
    };
    let mut all_boxes: BTreeMap<StableName, PictureBox> = now_boxes
        .iter()
        .map(|&(at, band)| {
            let part = index.name(at).clone();
            let item = PictureBox {
                part: part.clone(),
                band,
                removed: false,
                outside: index.is_outside_role(at),
            };
            (part, item)
        })
        .collect();
    let mut all_lines: BTreeMap<(StableName, StableName), LevelLine> = now
        .level_lines(now_open, false)
        .into_iter()
        .map(|line| ((line.from.clone(), line.to.clone()), line))
        .collect();
    if let Some((before, before_open)) =
        before.and_then(|before| Some((before, before.level_of(open.as_ref())?)))
    {
        let before_lines = before.lines(before_open);
        for (at, band) in boxes(&before.index, before_open, before_lines) {
            let part = before.index.name(at);
            if !all_boxes.contains_key(part) {
                // A part of the level in the compared map that is not a part
                // of the level now moved to a different level: its box is a
                // box of the change view only (07b, 08a).
                let item = PictureBox {
                    part: part.clone(),
                    band,
                    removed: index.find(part).is_none() || !band.is_outside(),
                    outside: before.index.is_outside_role(at),
                };
                all_boxes.insert(part.clone(), item);
            }
        }
        for line in before.level_lines(before_open, true) {
            all_lines
                .entry((line.from.clone(), line.to.clone()))
                .or_insert(line);
        }
    }
    let path = now_open
        .map(|at| {
            index.chains[at]
                .iter()
                .map(|&node| index.name(node).clone())
                .collect()
        })
        .unwrap_or_default();
    Level {
        open,
        parts,
        boxes: all_boxes.into_values().collect(),
        lines: all_lines.into_values().collect(),
        facts,
        more_outside: More::default(),
        path,
        request: None,
        flow: None,
        in_change: None,
        in_full: None,
    }
}
