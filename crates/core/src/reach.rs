//! The routes that reach each file, from the steps of the readers (33b, "Release C"): it answers which addresses a person must check after a change of a file.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use ikarita_model::{
    Interface, Map, NotFollowed, RouteGap, RouteStart, StableName, Stop, WayLimits,
};

use crate::request::app_of;
use crate::run::ReaderFacts;

use asks::Asked;
use ways::{One, Uses};

mod asks;
mod onward;
mod ways;

pub(crate) use onward::Ask;
pub use onward::Onward;
pub use ways::{WayFile, WayFunction, WayUse, Ways};

/// The numbers of the routes that reach one file, sorted. The number of a
/// route is its place in the list of the routes: the entry points `rest` of
/// each part, in the order of the map data.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reached {
    /// Each one uses the file.
    pub sure: Vec<u32>,
    /// The code does not say that each one does.
    pub approximate: Vec<u32>,
    /// The ones that have this name among their nearest ones, when a list of
    /// names is long (35c).
    pub nearest: Vec<u32>,
    /// The ones of `sure` that only have their route in the file: no request
    /// runs its code (37a).
    pub listed: Vec<u32>,
}

/// By path, each function with its first line and its name: its last line
/// and the routes that run it for sure.
pub type Runs = BTreeMap<String, BTreeMap<(u32, String), (u32, Vec<u32>)>>;

impl Reached {
    fn add(&mut self, number: u32, sure: bool) {
        if sure {
            self.sure.push(number);
        } else {
            self.approximate.push(number);
        }
    }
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
    /// What a person sees who follows one address (35a).
    pub ways: Ways,
    /// The code with its own way that an address asks and that is no address
    /// (35c). Its number comes after the ones of all routes: the library that
    /// runs it.
    pub pieces: Vec<Option<String>>,
    /// What the ways of an App leave out.
    pub way_limits: BTreeMap<StableName, WayLimits>,
    /// The routes of each App that its reader does not read.
    pub route_gaps: BTreeMap<StableName, BTreeSet<RouteGap>>,
    /// Each function that a request runs, also one that the way of the
    /// address does not name because it uses nothing (37a).
    pub runs: Runs,
    /// What each file asks through the ones after it (33i).
    pub onward: Onward,
}

impl Reach {
    /// True when the map can follow the address with this label (35a).
    #[must_use]
    pub fn follows(&self, map: &Map, label: &str) -> bool {
        let lines = self.ways.values().flat_map(|file| file.routes.values());
        let followed: HashSet<&u32> = lines.flatten().collect();
        let mut all = (0..).zip(routes(map));
        all.any(|(number, (_, own))| own == label && followed.contains(&number))
    }
}

/// The steps as a graph of numbers.
#[derive(Default)]
struct Graph<'f> {
    at: HashMap<&'f Stop, usize>,
    stops: Vec<&'f Stop>,
    next: Vec<Vec<(usize, bool)>>,
}

impl<'f> Graph<'f> {
    fn stop(&mut self, stop: &'f Stop) -> usize {
        *self.at.entry(stop).or_insert_with(|| {
            self.stops.push(stop);
            self.next.push(Vec::new());
            self.stops.len() - 1
        })
    }

    /// The stops that `start` reaches, with itself: only by sure steps or by
    /// each step. A `way` goes from no class into its functions: the class
    /// around a function does not run the others (35a).
    fn walk(&self, start: usize, sure: bool, way: bool, seen: &mut Seen) -> Vec<usize> {
        let whole = |at: usize| self.stops[at].is_whole();
        seen.walk += 1;
        let mut front = vec![start];
        let mut found = Vec::new();
        while let Some(at) = front.pop() {
            if std::mem::replace(&mut seen.last[at], seen.walk) == seen.walk {
                continue;
            }
            found.push(at);
            let inside = way && whole(at);
            let next = self.next[at].iter();
            let next = next.filter(|(to, own)| (*own || !sure) && !(inside && !whole(*to)));
            front.extend(next.map(|(to, _)| *to));
        }
        found
    }
}

impl Graph<'_> {
    /// Each stop of a way with the fewest steps to it, the nearest first.
    /// `before` gets the stop before each one.
    fn distances(
        &self,
        start: usize,
        seen: &mut Seen,
        before: &mut HashMap<usize, usize>,
    ) -> Vec<(usize, usize)> {
        seen.walk += 1;
        seen.last[start] = seen.walk;
        let mut found = vec![(start, 0)];
        let mut next = 0;
        while let Some((at, steps)) = found.get(next).copied() {
            next += 1;
            for (to, _) in &self.next[at] {
                let is_group = self.stops[at].is_whole() && !self.stops[*to].is_whole();
                if !is_group && std::mem::replace(&mut seen.last[*to], seen.walk) != seen.walk {
                    found.push((*to, steps + 1));
                    before.insert(*to, at);
                }
            }
        }
        found
    }
}

/// The last walk that saw each stop, by its number from 1. All walks use one
/// list, so a walk costs its own stops and not each stop of the map.
struct Seen {
    walk: usize,
    last: Vec<usize>,
    /// The routes that pass each stop for sure on their way.
    runs: Vec<Vec<u32>>,
}

/// The routes of a map, in the order of their numbers: the entry points
/// `rest` of each part, then the pages of each part.
pub(crate) fn routes(map: &Map) -> impl Iterator<Item = (&StableName, &str)> {
    let pages = map.parts.iter().flat_map(|part| {
        let own = part.pages.iter();
        own.map(|page| (&part.name, page.label.as_str()))
    });
    let rest = map.parts.iter().flat_map(|part| {
        let own = part.entry_points.iter();
        own.filter(|entry| entry.interface == Interface::Rest)
            .map(|entry| (&part.name, entry.label.as_str()))
    });
    rest.chain(pages)
}

/// Follows each route of the map to the files that it reaches.
pub(crate) fn reach(map: &Map, all: &[ReaderFacts]) -> Reach {
    let mut graph = Graph::default();
    let mut starts: HashMap<(&StableName, &str), (&RouteStart, usize)> = HashMap::new();
    let uses: Vec<Uses> = all.iter().map(|own| Uses::of(map, &own.facts)).collect();
    for (reader, ReaderFacts { facts, .. }) in all.iter().enumerate() {
        // The steps are in the order of their starts.
        let mut last: Option<(&Stop, usize)> = None;
        for step in &facts.steps {
            let from = match last {
                Some((stop, at)) if *stop == step.from => at,
                _ => graph.stop(&step.from),
            };
            last = Some((&step.from, from));
            let to = graph.stop(&step.to);
            graph.next[from].push((to, step.sure));
        }
        // A function with no step can be asked too.
        for own in &facts.asks {
            graph.stop(&own.from);
            graph.stop(&own.to);
        }
        for start in &facts.starts {
            if let Some(to) = &start.to {
                graph.stop(to);
            }
            let key = (&start.owner, start.label.as_str());
            starts.entry(key).or_insert((start, reader));
        }
    }
    let mut seen = Seen {
        walk: 0,
        last: vec![0; graph.stops.len()],
        runs: vec![Vec::new(); graph.stops.len()],
    };
    let mut reach: BTreeMap<&str, Reached> = BTreeMap::new();
    let mut ways = Ways::new();
    let mut way_limits = BTreeMap::new();
    let mut asked = Asked::new(routes(map), &starts, all);
    for (number, route) in (0..).zip(routes(map)) {
        let Some((start, reader)) = starts.get(&route) else {
            continue;
        };
        let declared = &start.place;
        // Only a reader that says what its ways leave out has ways.
        let limits = all[*reader].facts.way_limits.as_ref();
        if let Some(limits) = limits {
            let own = ways.entry(declared.path.clone()).or_default();
            let line = own.routes.entry(declared.line.unwrap_or(1));
            line.or_default().push(number);
            if start.way_in != declared.path {
                let own = ways.entry(start.way_in.clone()).or_default();
                own.way_in.push(number);
            }
            let through: BTreeSet<&String> = start.through.iter().collect();
            for path in through {
                if *path != declared.path && *path != start.way_in {
                    let own = ways.entry(path.clone()).or_default();
                    own.through.push(number);
                }
            }
            if let Some(app) = app_of(map, &start.owner) {
                let own = way_limits.entry(app.name.clone());
                own.or_insert_with(|| limits.clone());
            }
        }
        // The best answer of each file: first the files with the route and with each router that it passes.
        let routers = [&start.place.path, &start.way_in];
        let routers = routers.into_iter().chain(&start.through);
        let mut files: BTreeMap<&str, bool> = routers.map(|path| (path.as_str(), true)).collect();
        let listed: Vec<&str> = files.keys().copied().collect();
        let mut run: BTreeSet<&str> = BTreeSet::new();
        let to = start.to.as_ref().map(|to| (to, graph.at[to]));
        for (at, sure) in to.iter().flat_map(|(_, at)| [(*at, true), (*at, false)]) {
            for at in graph.walk(at, sure, false, &mut seen) {
                files.entry(&graph.stops[at].path).or_insert(sure);
                run.insert(&graph.stops[at].path);
            }
        }
        for (path, sure) in files {
            reach.entry(path).or_default().add(number, sure);
        }
        for path in listed.into_iter().filter(|path| !run.contains(path)) {
            reach.entry(path).or_default().listed.push(number);
        }
        if let (Some(to), Some(limits)) = (to, limits) {
            let one = One {
                number,
                to: to.0,
                start: to.1,
                nearest: limits.nearest,
            };
            uses[*reader].follow(&graph, &mut seen, &one, &mut asked, &mut ways);
        }
    }
    // The pieces can ask other pieces.
    while let Some((number, to, reader)) = asked.next() {
        let Some(start) = graph.at.get(to) else {
            continue;
        };
        let limits = all[reader].facts.way_limits.as_ref();
        let one = One {
            number,
            to,
            start: *start,
            nearest: limits.is_some_and(|own| own.nearest),
        };
        uses[reader].follow(&graph, &mut seen, &one, &mut asked, &mut ways);
    }
    let mut runs = Runs::new();
    for (stop, routes) in graph.stops.iter().zip(seen.runs) {
        let mut own = uses.iter();
        let own = own.find_map(|own| own.lines(stop));
        if let (Some(own), false) = (own, routes.is_empty()) {
            let file = runs.entry(own.at.path.clone()).or_default();
            file.insert((own.first, own.name.clone()), (own.last, routes));
        }
    }
    let limits = all.iter().flat_map(|reader| &reader.facts.not_followed);
    let mut route_gaps: BTreeMap<StableName, BTreeSet<RouteGap>> = BTreeMap::new();
    for own in limits.clone().filter(|own| !own.gaps.is_empty()) {
        let gaps = route_gaps.entry(own.app.clone()).or_default();
        gaps.extend(own.gaps.iter().cloned());
    }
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
        ways,
        pieces: asked.words(),
        way_limits,
        route_gaps,
        runs,
        onward: Onward::of(&graph, &uses),
    }
}

#[cfg(test)]
mod tests;
