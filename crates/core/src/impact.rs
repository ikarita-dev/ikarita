//! The reference walk of the impact view (07d, D47, D49, D140). Only the
//! tests use it: they write `expected/impact.json` with it, and the test
//! of the page compares the marks of the script with that file. The tool
//! never calls it; the script in the page runs the walk.

use std::collections::{HashMap, HashSet};

use ikarita_model::StableName;

use crate::flow::folder_box;
use crate::levels::{Band, Level, PictureBox};
use crate::neighbours::Graph;
use crate::request::Request;

/// The impact mark of a box or a line (07d).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ImpactMark {
    UsesDirect,
    UsesIndirect,
    UsedByDirect,
    UsedByIndirect,
}

impl ImpactMark {
    /// The machine value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            ImpactMark::UsesDirect => "uses-direct",
            ImpactMark::UsesIndirect => "uses-indirect",
            ImpactMark::UsedByDirect => "used-by-direct",
            ImpactMark::UsedByIndirect => "used-by-indirect",
        }
    }
}

/// The impact of each part that the page can select on one level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelImpact {
    pub open: Option<StableName>,
    /// By `part`.
    pub selected: Vec<Impact>,
}

/// The marks when one part is selected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Impact {
    pub part: StableName,
    /// Each box with a mark, by part.
    pub boxes: Vec<(StableName, ImpactMark)>,
    /// Each line with a mark, by `from`, then `to`.
    pub lines: Vec<(StableName, StableName, ImpactMark)>,
}

/// The impact of each box of now and of the open part, on each level, in
/// the order of the levels.
#[must_use]
pub fn impact(levels: &[Level]) -> Vec<LevelImpact> {
    levels
        .iter()
        .map(|level| {
            let mut selected: Vec<&StableName> =
                level.boxes_of_now().map(|item| &item.part).collect();
            selected.extend(level.open.as_ref());
            selected.sort();
            LevelImpact {
                open: level.open.clone(),
                selected: selected
                    .into_iter()
                    .map(|part| impact_of(level, part))
                    .collect(),
            }
        })
        .collect()
}

/// The picture with what `+N more` hides, when it hides a direct neighbour
/// of the selected part; else the level (07d, "The picture of the marks").
fn picture_for<'a>(level: &'a Level, selected: &StableName) -> &'a Level {
    let Some(full) = level.in_full.as_deref() else {
        return level;
    };
    let boxes = |own: &'a Level| own.boxes.iter().map(|item| &item.part).collect();
    let (shown, all): (HashSet<&StableName>, HashSet<&StableName>) = (boxes(level), boxes(full));
    let hidden = |part: &StableName| all.contains(part) && !shown.contains(part);
    let mut lines = full.lines.iter();
    let hides = lines.any(|line| {
        (&line.from == selected && hidden(&line.to)) || (&line.to == selected && hidden(&line.from))
    });
    if hides { full } else { level }
}

/// The marks of a level when `selected` is selected. A part with no box
/// of now on the level (a removed part) has no impact.
#[must_use]
pub fn impact_of(level: &Level, selected: &StableName) -> Impact {
    let level = picture_for(level, selected);
    let graph = Graph::with_ends(level);
    let frames = level.request.iter().flat_map(Request::folders);
    let frames: HashMap<usize, Vec<usize>> = frames
        .filter_map(|(folder, apps)| {
            let start = format!("{}/", folder.key());
            let names = graph.names.iter().enumerate();
            let inside =
                names.filter(|(_, name)| name.key().starts_with(&start) || apps.contains(name));
            let inside: Vec<usize> = inside.map(|(at, _)| at).collect();
            let at = *graph.number.get(folder)?;
            (!inside.is_empty()).then_some((at, inside))
        })
        .collect();
    // The open folder `src/` around the boxes of a flow (33c).
    let folder = level.flow.as_ref().map(|flow| folder_box(&flow.source));
    let seeds: Vec<usize> = if level.open.as_ref() == Some(selected) {
        // The parts of now of the level: the bands code and store. In a flow,
        // also the files of the App with no part, and the open folder (33c).
        let flow = level.flow.iter().flat_map(|flow| &flow.boxes);
        // A row can be the own file of the open part, `mod.rs` (33i).
        let is_row = |own: &&PictureBox| level.request.is_some() && own.band == Band::Code;
        let rows = level.boxes_of_now().filter(is_row).map(|own| &own.part);
        level
            .parts
            .iter()
            .chain(flow.filter(|own| !own.removed).map(|own| &own.part))
            .chain(folder.as_ref())
            // A line can end at the frame of the open part (33i, "Rust").
            .chain([selected])
            .chain(rows)
            .filter_map(|part| graph.number.get(part).copied())
            .collect()
    } else {
        // A folder that shows its files stands for them (33i).
        let own = graph.number.get(selected).copied();
        let inside = own.and_then(|at| frames.get(&at)).into_iter().flatten();
        own.into_iter().chain(inside.copied()).collect()
    };
    let mut impact = Impact {
        part: selected.clone(),
        boxes: Vec::new(),
        lines: Vec::new(),
    };
    if seeds.is_empty() {
        return impact;
    }
    let stops: HashSet<usize> = frames.keys().copied().collect();
    let uses = graph.depths(&seeds, false, &stops);
    let used_by = graph.depths(&seeds, true, &stops);
    let seed: HashSet<usize> = seeds.iter().copied().collect();
    let result = |depth: Option<usize>| depth.filter(|depth| *depth > 0);
    let direct = |at: usize| uses[at] == Some(1) || used_by[at] == Some(1);
    // The boxes in the open folder have the marks, and the folder only when no
    // box in it has a direct one (33c).
    let inner = level.flow.iter().flat_map(|flow| &flow.boxes);
    let mut inner = inner.filter_map(|own| graph.number.get(&own.part));
    let folder = folder.and_then(|name| graph.number.get(&name).copied());
    let folder = folder.filter(|_| inner.any(|&at| direct(at)));
    // A box in a folder that shows its files has the mark, not the folder.
    let stands_for = |at: usize| {
        frames.get(&at).is_some_and(|inside| {
            let mut boxes = inside.iter().filter(|own| **own < graph.box_count);
            boxes.any(|&own| result(uses[own]).or(result(used_by[own])).is_some())
        })
    };
    let boxes = &graph.names[..graph.box_count];
    for (at, name) in boxes.iter().enumerate() {
        if seed.contains(&at) || folder == Some(at) || stands_for(at) {
            continue;
        }
        let mark = match (result(uses[at]), result(used_by[at])) {
            (None, None) => continue,
            (Some(1), Some(depth)) if depth > 1 => ImpactMark::UsesDirect,
            (Some(_), Some(1)) | (None, Some(1)) => ImpactMark::UsedByDirect,
            (Some(_), Some(_)) | (None, Some(_)) => ImpactMark::UsedByIndirect,
            (Some(1), None) => ImpactMark::UsesDirect,
            (Some(_), None) => ImpactMark::UsesIndirect,
        };
        impact.boxes.push(((*name).clone(), mark));
    }
    // A way can go through the open folder, so its lines have the mark.
    let is_marked = |at: usize| !seed.contains(&at) && !stands_for(at);
    let in_uses = |at: usize| is_marked(at) && uses[at].is_some();
    let in_used_by = |at: usize| is_marked(at) && used_by[at].is_some();
    // A line to a part with no box has no drawing.
    let is_drawn = |at: usize| at < graph.box_count || level.open.as_ref() == Some(graph.names[at]);
    let ends = level.lines.iter().map(|line| (&line.from, &line.to));
    let on_cards = level.request.as_ref().map(|own| own.on_cards(ends));
    for (at, line) in level
        .lines
        .iter()
        .enumerate()
        .filter(|(_, own)| !own.removed)
    {
        if on_cards.as_ref().is_some_and(|own| own.contains(&at)) {
            continue;
        }
        let (Some(&from), Some(&to)) = (graph.number.get(&line.from), graph.number.get(&line.to))
        else {
            continue;
        };
        if !is_drawn(from) || !is_drawn(to) {
            continue;
        }
        let mark = if seed.contains(&from) && seed.contains(&to) {
            continue;
        } else if seed.contains(&from) {
            ImpactMark::UsesDirect
        } else if seed.contains(&to) {
            ImpactMark::UsedByDirect
        } else if in_used_by(from) && in_used_by(to) {
            ImpactMark::UsedByIndirect
        } else if in_uses(from) && in_uses(to) {
            ImpactMark::UsesIndirect
        } else {
            continue;
        };
        impact
            .lines
            .push((line.from.clone(), line.to.clone(), mark));
    }
    impact
}

#[cfg(test)]
mod tests;
