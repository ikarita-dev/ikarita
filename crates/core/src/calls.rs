//! The line from a website to its API (22c, "The line from a website to
//! its API"; D310, D311): each call of a file of a website to a path of its
//! own site goes to the part that serves that path.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{
    FactKind, Interface, NotLookedFor, PartFact, PathCallFact, Place, StableName, route_match,
};

use crate::merge::Use;
use crate::run::ReaderFacts;
use crate::served::Parts;

/// The text of the entry of a website App with no server (22c).
pub(crate) const NO_SERVER: &str = "calls of a website to a path that no part of the map serves";

/// The words of the Apps of a framework that serve their own routes
/// (22c, case 3); a Rails app and an app of a PHP framework serve the calls
/// of their own browser code (27e, D421; 31f, D584).
const FRAMEWORKS: [&str; 7] = [
    "Next.js app",
    "Astro website",
    "SvelteKit app",
    "Rails app",
    "Laravel app",
    "Symfony app",
    "CakePHP app",
];

/// The servers of a website App: by the App, each part that serves it,
/// and whether it is a Worker (cases 1 and 2) or the framework (case 3).
#[derive(Default)]
pub(crate) struct Servers {
    /// The Worker of each fact `served-folder`, by the part that it
    /// serves (case 1).
    pub(crate) serves: Vec<(StableName, StableName)>,
    /// A Worker and the App of its served folder, when the two are one
    /// part or one contains the other (case 2).
    pub(crate) inner: Vec<(StableName, StableName)>,
}

/// The `calls` relations of the path calls, and the entries of the Apps
/// with no server.
pub(crate) fn calls_uses(all: &[ReaderFacts], servers: &Servers) -> (Vec<Use>, Vec<NotLookedFor>) {
    let facts: Vec<&PathCallFact> = all.iter().flat_map(|f| &f.facts.path_calls).collect();
    if facts.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let parts = Parts::new(all);
    let mut children: HashMap<&StableName, Vec<&PartFact>> = HashMap::new();
    for part in parts.by_name.values() {
        if let Some(parent) = &part.parent {
            children.entry(parent).or_default().push(part);
        }
    }
    let mut routes: HashMap<&StableName, Vec<Route<'_>>> = HashMap::new();
    let mut uses: BTreeMap<(StableName, StableName, String), Place> = BTreeMap::new();
    let mut lonely: BTreeMap<&StableName, &Place> = BTreeMap::new();
    for fact in facts {
        let from = &fact.from;
        let app = parts.top(from);
        let chain = chain(&parts, from);
        let mut found: Vec<(&StableName, bool)> = Vec::new();
        for (server, website) in &servers.serves {
            if chain.contains(&website) {
                found.push((server, true));
            }
        }
        for (server, website) in &servers.inner {
            if website == app {
                found.push((server, true));
            }
        }
        if parts
            .by_name
            .get(app)
            .is_some_and(|part| FRAMEWORKS.contains(&part.word.as_str()))
        {
            found.push((app, false));
        }
        if found.is_empty() {
            let first = lonely.entry(app).or_insert(&fact.place);
            if fact.place < **first {
                *first = &fact.place;
            }
            continue;
        }
        for (server, worker) in found {
            let list = routes
                .entry(server)
                .or_insert_with(|| routes_of(&parts, &children, server));
            let matched: Vec<&Route<'_>> = list
                .iter()
                .filter(|(_, _, route)| route_match(route, &fact.path, fact.open).is_some())
                .collect();
            let owners = owners_of(&matched, fact.method.as_deref());
            let target = match owners.iter().next() {
                Some(owner) if owners.len() == 1 && !chain.contains(owner) => Some(*owner),
                _ if worker && !chain.contains(&server) => Some(server),
                _ => None,
            };
            if let Some(to) = target {
                let key = (from.clone(), to.clone(), fact.path.clone());
                let place = uses.entry(key).or_insert_with(|| fact.place.clone());
                if fact.place < *place {
                    *place = fact.place.clone();
                }
            }
        }
    }
    let uses = uses
        .into_iter()
        .map(|((from, to, path), place)| Use {
            from,
            to,
            fact: FactKind::Calls,
            place,
            name: Some(path),
        })
        .collect();
    let entries = lonely
        .into_values()
        .map(|place| NotLookedFor {
            text: NO_SERVER.to_owned(),
            place: Some(place.clone()),
        })
        .collect();
    (uses, entries)
}

/// A route of a server: its owner, its method and its path.
type Route<'a> = (&'a StableName, &'a str, &'a str);

/// The owners of the routes that match a path. When they are two or
/// more and the call has a literal method, only the routes of that method
/// (or `ANY`) count (22c, D482).
fn owners_of<'a>(matched: &[&Route<'a>], method: Option<&str>) -> BTreeSet<&'a StableName> {
    let all: BTreeSet<&StableName> = matched.iter().map(|(owner, _, _)| *owner).collect();
    let Some(method) = method.filter(|_| all.len() > 1) else {
        return all;
    };
    matched
        .iter()
        .filter(|(_, of, _)| *of == method || *of == "ANY")
        .map(|(owner, _, _)| *owner)
        .collect()
}

/// The part and each part that contains it.
fn chain<'a>(parts: &Parts<'a>, from: &'a StableName) -> Vec<&'a StableName> {
    let mut seen = vec![from];
    let mut next = from;
    for _ in 0..=parts.by_name.len() {
        match parts
            .by_name
            .get(next)
            .and_then(|part| part.parent.as_ref())
        {
            Some(parent) => {
                seen.push(parent);
                next = parent;
            }
            None => break,
        }
    }
    seen
}

/// The routes of a server: the `rest` entry points of the server and of
/// each part inside it, with their owner, their method and their path.
fn routes_of<'a>(
    parts: &Parts<'a>,
    children: &HashMap<&'a StableName, Vec<&'a PartFact>>,
    server: &'a StableName,
) -> Vec<Route<'a>> {
    let mut list = Vec::new();
    let mut stack: Vec<&PartFact> = parts.by_name.get(server).copied().into_iter().collect();
    let mut seen = BTreeSet::new();
    while let Some(part) = stack.pop() {
        if !seen.insert(&part.name) {
            continue;
        }
        for entry in &part.entry_points {
            if entry.interface == Interface::Rest
                && let Some((method, route)) = entry.label.split_once(' ')
            {
                list.push((&part.name, method, route));
            }
        }
        stack.extend(children.get(&part.name).into_iter().flatten().copied());
    }
    list
}

#[cfg(test)]
mod tests;
