//! The neighbours of each part, for the card and the committed map (07b,
//! "The neighbours of a part", D40, D43, D48, D49): the direct parts that
//! it uses and that use it, on the level that it is on, and the number of
//! indirect parts.

use std::collections::HashMap;
#[cfg(any(test, feature = "reference"))]
use std::collections::HashSet;

use ikarita_model::{Map, Relation, StableName};

use crate::levels::{Level, LevelLine, levels};

/// The neighbours of one part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Neighbours {
    pub part: StableName,
    /// The parts that it uses directly, by part.
    pub uses: Vec<Neighbour>,
    /// The parts that use it directly, by part.
    pub used_by: Vec<Neighbour>,
    /// The parts that it uses through one part or more.
    pub indirect_uses: usize,
    /// The parts that use it through one part or more.
    pub indirect_used_by: usize,
}

/// One direct neighbour, with the fields of its line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Neighbour {
    pub part: StableName,
    pub exact: bool,
    pub direct: Option<Relation>,
    pub inside_count: usize,
}

/// The neighbours of each part of the map, sorted by part. They use the
/// levels of the map with no compared map.
#[must_use]
pub fn neighbours(map: &Map) -> Vec<Neighbours> {
    let mut all: Vec<Neighbours> = levels(map, None).iter().flat_map(of_level).collect();
    all.sort_by(|a, b| a.part.cmp(&b.part));
    all
}

/// The lines of now of one level as a graph: the boxes by number, and the
/// numbers of the ends of each line, in both directions.
pub(crate) struct Graph<'a> {
    pub names: Vec<&'a StableName>,
    pub number: HashMap<&'a StableName, usize>,
    /// For each box, the lines from it: (the other end, the line).
    pub uses: Vec<Vec<(usize, &'a LevelLine)>>,
    /// For each box, the lines to it: (the other end, the line).
    pub used_by: Vec<Vec<(usize, &'a LevelLine)>>,
    /// The names after these ones have no box.
    #[cfg(any(test, feature = "reference"))]
    pub box_count: usize,
}

impl<'a> Graph<'a> {
    /// The graph of the boxes and the lines of now of a level.
    pub(crate) fn new(level: &'a Level) -> Self {
        Self::of(level, level.boxes_of_now().map(|item| &item.part).collect())
    }

    /// The same with the parts that have a line and no box (33i).
    #[cfg(any(test, feature = "reference"))]
    pub(crate) fn with_ends(level: &'a Level) -> Self {
        let mut names: Vec<&StableName> = level.boxes_of_now().map(|item| &item.part).collect();
        let box_count = names.len();
        let mut known: HashSet<&StableName> = names.iter().copied().collect();
        for name in level.lines_of_now().flat_map(|line| [&line.from, &line.to]) {
            if known.insert(name) {
                names.push(name);
            }
        }
        Graph {
            box_count,
            ..Self::of(level, names)
        }
    }

    fn of(level: &'a Level, names: Vec<&'a StableName>) -> Self {
        let number: HashMap<&StableName, usize> = names
            .iter()
            .enumerate()
            .map(|(at, name)| (*name, at))
            .collect();
        let mut uses = vec![Vec::new(); names.len()];
        let mut used_by = vec![Vec::new(); names.len()];
        for line in level.lines_of_now() {
            if let (Some(&from), Some(&to)) = (number.get(&line.from), number.get(&line.to)) {
                uses[from].push((to, line));
                used_by[to].push((from, line));
            }
        }
        Graph {
            #[cfg(any(test, feature = "reference"))]
            box_count: names.len(),
            names,
            number,
            uses,
            used_by,
        }
    }

    /// The depth of each box in a walk from the seeds (07b, 07d), on the
    /// lines from `from` to `to` (`uses`) or against them (`used_by`).
    /// The seeds have depth 0; a box that the walk does not reach has
    /// none. It does not go on from the boxes in `stops`.
    #[cfg(any(test, feature = "reference"))]
    pub(crate) fn depths(
        &self,
        seeds: &[usize],
        against: bool,
        stops: &HashSet<usize>,
    ) -> Vec<Option<usize>> {
        let edges = if against { &self.used_by } else { &self.uses };
        let mut depth: Vec<Option<usize>> = vec![None; self.names.len()];
        let mut round: Vec<usize> = Vec::new();
        for &seed in seeds {
            if depth[seed].is_none() {
                depth[seed] = Some(0);
                round.push(seed);
            }
        }
        let mut k = 0;
        while !round.is_empty() {
            k += 1;
            let mut next = Vec::new();
            for at in round {
                if k > 1 && stops.contains(&at) {
                    continue;
                }
                for &(other, _) in &edges[at] {
                    if depth[other].is_none() {
                        depth[other] = Some(k);
                        next.push(other);
                    }
                }
            }
            round = next;
        }
        depth
    }
}

/// The walk of the indirect parts, with buffers that each walk uses
/// again, so that a level does not make two lists of its size for each
/// part.
struct Walk {
    /// The number of the last walk that reached each box.
    seen: Vec<usize>,
    walks: usize,
    round: Vec<usize>,
    next: Vec<usize>,
}

impl Walk {
    fn new(boxes: usize) -> Self {
        Walk {
            seen: vec![0; boxes],
            walks: 0,
            round: Vec::new(),
            next: Vec::new(),
        }
    }

    /// The number of parts at depth 2 or more from the box (07b): the
    /// same count as `Graph::depths` gives, with no list of depths.
    fn indirect(&mut self, graph: &Graph, at: usize, against: bool) -> usize {
        let edges = if against { &graph.used_by } else { &graph.uses };
        self.walks += 1;
        let walk = self.walks;
        self.seen[at] = walk;
        self.round.clear();
        self.round.push(at);
        let mut depth = 0;
        let mut count = 0;
        while !self.round.is_empty() {
            depth += 1;
            self.next.clear();
            for &from in &self.round {
                for &(other, _) in &edges[from] {
                    if self.seen[other] != walk {
                        self.seen[other] = walk;
                        self.next.push(other);
                        if depth >= 2 {
                            count += 1;
                        }
                    }
                }
            }
            std::mem::swap(&mut self.round, &mut self.next);
        }
        count
    }
}

/// The neighbours of each part of one level (the parts whose parent is
/// its open part).
pub(crate) fn of_level(level: &Level) -> Vec<Neighbours> {
    let graph = Graph::new(level);
    let neighbour = |(other, line): &(usize, &LevelLine)| Neighbour {
        part: graph.names[*other].clone(),
        exact: line.exact,
        direct: line.direct.clone(),
        inside_count: line.inside_count,
    };
    let mut walk = Walk::new(graph.names.len());
    level
        .parts
        .iter()
        .filter_map(|part| {
            let at = *graph.number.get(part)?;
            // The lines of a box are in the order of the lines, by `from`
            // then `to`: by part for each list.
            let mut uses: Vec<Neighbour> = graph.uses[at].iter().map(neighbour).collect();
            let mut used_by: Vec<Neighbour> = graph.used_by[at].iter().map(neighbour).collect();
            uses.sort_by(|a, b| a.part.cmp(&b.part));
            used_by.sort_by(|a, b| a.part.cmp(&b.part));
            Some(Neighbours {
                part: part.clone(),
                uses,
                used_by,
                indirect_uses: walk.indirect(&graph, at, false),
                indirect_used_by: walk.indirect(&graph, at, true),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
