//! The routes that reach each file, from the steps of the readers (33b, "Release C"): it answers which addresses a person must check after a change of a file.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{Interface, Map, NotFollowed, RouteStart, StableName, Stop};

use crate::request::app_of;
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
    /// The Apps whose steps say what the code can reach, and not what each
    /// request does (33c, D835).
    pub can: BTreeSet<StableName>,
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

    /// Each stop that a route reaches from `start`, only by sure steps or by
    /// each step.
    fn walk(&self, start: usize, sure: bool, seen: &mut Seen) -> Vec<usize> {
        seen.walk += 1;
        let mut reached = Vec::new();
        let mut front = vec![start];
        while let Some(at) = front.pop() {
            if std::mem::replace(&mut seen.last[at], seen.walk) == seen.walk {
                continue;
            }
            reached.push(at);
            let next = self.next[at].iter();
            front.extend(next.filter(|(_, own)| *own || !sure).map(|(to, _)| *to));
        }
        reached
    }
}

/// The last walk that saw each stop, by its number from 1. All walks use one
/// list, so a walk costs its own stops and not each stop of the map.
struct Seen {
    walk: usize,
    last: Vec<usize>,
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
    let mut starts: HashMap<(&StableName, &str), (&RouteStart, Option<usize>)> = HashMap::new();
    for ReaderFacts { facts, .. } in all {
        for step in &facts.steps {
            let from = graph.stop(&step.from);
            let to = graph.stop(&step.to);
            graph.next[from].push((to, step.sure));
        }
        for start in &facts.starts {
            let to = start.to.as_ref().map(|to| graph.stop(to));
            let key = (&start.owner, start.label.as_str());
            starts.entry(key).or_insert((start, to));
        }
    }
    let mut seen = Seen {
        walk: 0,
        last: vec![0; graph.paths.len()],
    };
    let mut reach: BTreeMap<&str, Reached> = BTreeMap::new();
    for (number, route) in (0..).zip(routes(map)) {
        let Some((start, to)) = starts.get(&route) else {
            continue;
        };
        // The best answer of each file.
        // The files with the route and with each router that it passes.
        let routers = [&start.place.path, &start.way_in];
        let routers = routers.into_iter().chain(&start.through);
        let mut files: BTreeMap<&str, bool> =
            routers.map(|path| (path.as_str(), true)).collect();
        for (to, sure) in to.iter().flat_map(|to| [(*to, true), (*to, false)]) {
            for at in graph.walk(to, sure, &mut seen) {
                files.entry(graph.paths[at]).or_insert(sure);
            }
        }
        for (path, sure) in files {
            let reached = reach.entry(path).or_default();
            if sure {
                reached.sure.push(number);
            } else {
                reached.approximate.push(number);
            }
        }
    }
    let limits = all.iter().flat_map(|reader| &reader.facts.not_followed);
    let can = all.iter().filter(|reader| reader.facts.can_reach);
    let can = can.flat_map(|reader| &reader.facts.starts);
    let can = can.filter_map(|start| app_of(map, &start.owner));
    Reach {
        can: can.map(|app| app.name.clone()).collect(),
        not_followed: limits.filter(|_| !reach.is_empty()).cloned().collect(),
        files: reach
            .into_iter()
            .map(|(path, reached)| (path.to_owned(), reached))
            .collect(),
    }
}

#[cfg(test)]
mod tests;
