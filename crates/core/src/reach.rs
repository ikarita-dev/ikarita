//! The routes that reach each file, from the steps of the readers (33b, "Release C"): it answers which addresses a person must check after a change of a file.

use std::collections::{BTreeMap, HashMap};

use ikarita_model::{Interface, Map, NotFollowed, ReaderId, StableName, Stop};

use crate::run::ReaderFacts;

/// The numbers of the routes that reach one file, sorted. The number of a
/// route is its place in the list of the routes: the entry points `rest` of
/// each part, in the order of the map data.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reached {
    /// Each one uses the file.
    pub sure: Vec<u32>,
    /// The code does not say that each one does.
    pub approximate: Vec<u32>,
}

/// The files that a route reaches, and what the readers do not follow.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reach {
    /// By path.
    pub files: BTreeMap<String, Reached>,
    /// One sentence for an App.
    pub not_followed: Vec<NotFollowed>,
}

/// The steps as a graph of numbers.
#[derive(Default)]
struct Graph<'f> {
    at: HashMap<&'f Stop, usize>,
    paths: Vec<&'f str>,
    next: Vec<Vec<(usize, bool)>>,
}

impl<'f> Graph<'f> {
    fn stop(&mut self, stop: &'f Stop) -> usize {
        *self.at.entry(stop).or_insert_with(|| {
            self.paths.push(&stop.path);
            self.next.push(Vec::new());
            self.paths.len() - 1
        })
    }

    /// Marks each stop that `front` reaches, only by sure steps or by each
    /// step.
    fn walk(&self, mut front: Vec<usize>, sure: bool, seen: &mut [bool]) {
        while let Some(at) = front.pop() {
            if std::mem::replace(&mut seen[at], true) {
                continue;
            }
            let next = self.next[at].iter();
            front.extend(next.filter(|(_, own)| *own || !sure).map(|(to, _)| *to));
        }
    }
}

/// The routes of a map, in the order of their numbers.
pub(crate) fn routes(map: &Map) -> impl Iterator<Item = (&StableName, &str)> {
    map.parts.iter().flat_map(|part| {
        let own = part.entry_points.iter();
        own.filter(|entry| entry.interface == Interface::Rest)
            .map(|entry| (&part.name, entry.label.as_str()))
    })
}

/// Follows each route of the map to the files that it reaches.
pub(crate) fn reach(map: &Map, all: &[ReaderFacts]) -> Reach {
    let mut graph = Graph::default();
    let mut starts: HashMap<(&StableName, &str), (&str, Option<usize>)> = HashMap::new();
    // The words of the card say "uses", and the ones of Rust are not made yet: they say "can" (33c, D835).
    let ready = all.iter().filter(|all| all.reader != ReaderId::Rust);
    for ReaderFacts { facts, .. } in ready {
        for step in &facts.steps {
            let from = graph.stop(&step.from);
            let to = graph.stop(&step.to);
            graph.next[from].push((to, step.sure));
        }
        for start in &facts.starts {
            let to = start.to.as_ref().map(|to| graph.stop(to));
            let key = (&start.owner, start.label.as_str());
            starts.entry(key).or_insert((&start.place.path, to));
        }
    }
    let mut reach: BTreeMap<String, Reached> = BTreeMap::new();
    for (number, route) in (0..).zip(routes(map)) {
        let Some((declared, to)) = starts.get(&route) else {
            continue;
        };
        // The best answer of each file.
        let mut files: BTreeMap<&str, bool> = BTreeMap::from([(*declared, true)]);
        for sure in [true, false] {
            let mut seen = vec![false; graph.paths.len()];
            graph.walk(to.iter().copied().collect(), sure, &mut seen);
            for (path, _) in graph.paths.iter().zip(&seen).filter(|(_, seen)| **seen) {
                files.entry(path).or_insert(sure);
            }
        }
        for (path, sure) in files {
            let reached = reach.entry(path.to_owned()).or_default();
            if sure {
                reached.sure.push(number);
            } else {
                reached.approximate.push(number);
            }
        }
    }
    let limits = all.iter().flat_map(|reader| &reader.facts.not_followed);
    Reach {
        not_followed: limits.filter(|_| !reach.is_empty()).cloned().collect(),
        files: reach,
    }
}

#[cfg(test)]
mod tests;
