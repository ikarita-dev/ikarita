//! The way of each address (35a): the line of the routes, the function that answers, and the tables and the services that the code of this address can use, each with its place.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{
    Facts, FunctionLines, Map, Place, Role, StableName, Stop, TableAccess, is_query_file,
};

use super::{Graph, Reached, Seen};

/// What a function does at a line, for a person who follows an address.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WayUse {
    Reads(String),
    Writes(String),
    /// A query whose table the code does not name.
    Open,
    Calls(StableName),
    /// The path of a page that the function makes.
    Shows(String),
}

/// One function on the way of an address.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WayFunction {
    /// Its last line; 0 for a line outside all functions.
    pub last: u32,
    /// The routes that it answers.
    pub answers: Vec<u32>,
    /// By line, the routes that can come there.
    pub uses: BTreeMap<(u32, WayUse), Reached>,
}

/// The ways of the addresses through one file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WayFile {
    /// The routes that each line of the file sends to the code.
    pub routes: BTreeMap<u32, Vec<u32>>,
    /// The routes that come in at this file and are in another one.
    pub way_in: Vec<u32>,
    /// The routes whose routers this file joins on the way.
    pub through: Vec<u32>,
    /// By the first line and the name; no name for a line outside all
    /// functions.
    pub functions: BTreeMap<(u32, String), WayFunction>,
}

/// By path.
pub type Ways = BTreeMap<String, WayFile>;

/// What the code does at one place.
struct Use<'f> {
    /// The function around the place: a class can run a function of the
    /// class above it, so the stop of the fact can be another one.
    function: &'f FunctionLines,
    line: u32,
    what: WayUse,
    sure: bool,
}

/// What each stop does, from the facts and from the relations to a service.
pub(super) struct Uses<'f> {
    functions: HashMap<&'f Stop, &'f FunctionLines>,
    at: HashMap<&'f Stop, Vec<Use<'f>>>,
    /// By path, the services that a line outside all functions names: an
    /// import, or a constant with an address.
    named: HashMap<&'f str, Vec<(u32, &'f StableName)>>,
}

impl<'f> Uses<'f> {
    /// The uses of one reader.
    pub(super) fn of(map: &'f Map, facts: &'f Facts) -> Self {
        let functions: HashMap<&Stop, &FunctionLines> =
            facts.functions.iter().map(|own| (&own.at, own)).collect();
        let mut by_path: HashMap<&str, Vec<&FunctionLines>> = HashMap::new();
        for own in &facts.functions {
            by_path.entry(&own.at.path).or_default().push(own);
        }
        // The smallest function around a line. A line at the top of a file,
        // for example an import, has none.
        let around = |path: &str, line: u32| {
            let all = by_path.get(path).into_iter().flatten().copied();
            let own = all.filter(|own| (own.first..=own.last).contains(&line));
            own.min_by_key(|own| own.last - own.first)
        };
        let mut at: HashMap<&Stop, Vec<Use>> = HashMap::new();
        let mut add = |from: Option<&'f Stop>, place: (&str, Option<u32>), what, sure| {
            let (path, Some(line)) = place else { return };
            let Some(function) = around(path, line) else {
                return;
            };
            at.entry(from.unwrap_or(&function.at))
                .or_default()
                .push(Use {
                    function,
                    line,
                    what,
                    sure,
                });
        };
        for table in &facts.tables {
            let name = table.table.clone();
            let what = match table.access {
                TableAccess::Read => WayUse::Reads(name),
                TableAccess::Write => WayUse::Writes(name),
            };
            let place = (&*table.place.path, table.place.line);
            add(Some(&table.from), place, what, table.sure);
        }
        for open in &facts.open_queries {
            let place = (&*open.place.path, open.place.line);
            add(Some(&open.from), place, WayUse::Open, true);
        }
        let mut named: HashMap<&str, Vec<(u32, &StableName)>> = HashMap::new();
        for (place, name) in services(map) {
            if let (true, Some(line)) = (facts.can_reach, place.line)
                && around(&place.path, line).is_none()
            {
                named.entry(&place.path).or_default().push((line, name));
            }
            let place = (&*place.path, place.line);
            add(None, place, WayUse::Calls(name.clone()), true);
        }
        // A PHP route has its page itself (33a).
        for step in facts.steps.iter().filter(|_| facts.can_reach) {
            let page = &step.to;
            if page.member.is_some() || is_query_file(&page.path) {
                continue;
            }
            if let Some(function) = functions.get(&step.from) {
                at.entry(&step.from).or_default().push(Use {
                    function,
                    line: function.first,
                    what: WayUse::Shows(page.path.clone()),
                    sure: step.sure,
                });
            }
        }
        Uses {
            functions,
            at,
            named,
        }
    }

    /// Adds the way of one route. A class around a function does not run
    /// its other functions: they are no part of the way.
    pub(super) fn follow(
        &self,
        graph: &Graph<'f>,
        seen: &mut Seen,
        number: u32,
        (to, start): (&'f Stop, usize),
        ways: &mut Ways,
    ) {
        if let Some(own) = self.functions.get(to) {
            function(ways, own).answers.push(number);
        }
        let mut best: BTreeMap<usize, bool> = BTreeMap::new();
        for sure in [true, false] {
            for at in graph.walk(start, sure, true, seen) {
                best.entry(at).or_insert(sure);
            }
        }
        // The best answer of each use.
        let mut all: BTreeMap<(&FunctionLines, u32, &WayUse), bool> = BTreeMap::new();
        let mut files: BTreeSet<&str> = BTreeSet::new();
        for (at, is_sure) in best {
            files.insert(&graph.stops[at].path);
            let uses = self.at.get(graph.stops[at]).into_iter().flatten();
            for own in uses {
                let sure = own.sure && is_sure;
                let key = (own.function, own.line, &own.what);
                *all.entry(key).or_default() |= sure;
            }
        }
        for ((own, line, what), sure) in all {
            let uses = &mut function(ways, own).uses;
            let use_at = uses.entry((line, what.clone())).or_default();
            use_at.add(number, sure);
        }
        // The code passes the file: perhaps it uses the service.
        for path in files {
            for (line, service) in self.named.get(path).into_iter().flatten() {
                let file = ways.entry(path.to_owned()).or_default();
                let own = file.functions.entry((*line, String::new())).or_default();
                let what = WayUse::Calls((*service).clone());
                own.uses
                    .entry((*line, what))
                    .or_default()
                    .add(number, false);
            }
        }
    }
}

fn function<'w>(ways: &'w mut Ways, own: &FunctionLines) -> &'w mut WayFunction {
    let file = ways.entry(own.at.path.clone()).or_default();
    let key = (own.first, own.name.clone());
    let made = file.functions.entry(key).or_default();
    made.last = own.last;
    made
}

/// The places where the code uses a service outside the repository.
fn services(map: &Map) -> impl Iterator<Item = (&Place, &StableName)> {
    let outside = |name: &StableName| {
        let found = map.parts.binary_search_by(|part| part.name.cmp(name));
        found.is_ok_and(|at| map.parts[at].role == Role::Outside)
    };
    let all = map.relations.iter().filter(move |own| outside(&own.to));
    all.flat_map(|own| {
        let places = own.found.iter().map(|found| &found.place);
        places.map(|place| (place, &own.to))
    })
}

#[cfg(test)]
mod tests;
