//! The reference walk of the impact view (07d, D47, D49, D140). Only the
//! tests use it: they write `expected/impact.json` with it, and the test
//! of the page compares the marks of the script with that file. The tool
//! never calls it; the script in the page runs the walk.

use std::collections::HashSet;

use ikarita_model::StableName;

use crate::flow::folder_box;
use crate::levels::Level;
use crate::neighbours::Graph;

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

/// The marks of a level when `selected` is selected. A part with no box
/// of now on the level (a removed part) has no impact.
#[must_use]
pub fn impact_of(level: &Level, selected: &StableName) -> Impact {
    let graph = Graph::new(level);
    let seeds: Vec<usize> = if level.open.as_ref() == Some(selected) {
        // The parts of now of the level: the bands code and store. In a flow,
        // also the files of the App with no part (33c).
        let flow = level.flow.iter().flat_map(|flow| &flow.boxes);
        level
            .parts
            .iter()
            .chain(flow.filter(|own| !own.removed).map(|own| &own.part))
            .filter_map(|part| graph.number.get(part).copied())
            .collect()
    } else {
        graph.number.get(selected).copied().into_iter().collect()
    };
    let mut impact = Impact {
        part: selected.clone(),
        boxes: Vec::new(),
        lines: Vec::new(),
    };
    if seeds.is_empty() {
        return impact;
    }
    let uses = graph.depths(&seeds, false);
    let used_by = graph.depths(&seeds, true);
    let seed: HashSet<usize> = seeds.iter().copied().collect();
    let result = |depth: Option<usize>| depth.filter(|depth| *depth > 0);
    // The boxes in the open folder `src/` have the marks, not the folder (33c).
    let folder = level.flow.as_ref().map(|flow| folder_box(&flow.source));
    let folder = folder.and_then(|name| graph.number.get(&name).copied());
    for (at, name) in graph.names.iter().enumerate() {
        if seed.contains(&at) || folder == Some(at) {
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
    let in_uses = |at: usize| !seed.contains(&at) && folder != Some(at) && uses[at].is_some();
    let in_used_by = |at: usize| !seed.contains(&at) && folder != Some(at) && used_by[at].is_some();
    for line in level.lines_of_now() {
        let (Some(&from), Some(&to)) = (graph.number.get(&line.from), graph.number.get(&line.to))
        else {
            continue;
        };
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
