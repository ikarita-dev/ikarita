//! The labels of the routes: each path with the prefixes of the routers
//! around it.

use std::collections::{BTreeMap, HashMap, HashSet};

use ikarita_model::{Budget, HOLE, Place};

use super::{Found, Key, Route, Routers};
use crate::request::words::Routes;

/// The path of the routers around a router, and the outer one.
type Way = (String, Option<usize>);

/// The most prefixes of one router.
const PREFIXES: usize = 64;

impl Routers<'_, '_, '_> {
    /// The routes with their complete paths.
    pub(super) fn labels(mut self) -> Found {
        let mut known = HashMap::new();
        let makers = self.makers();
        let mut found = Found {
            middleware: self.middleware,
            ..Found::default()
        };
        let mut budgets: BTreeMap<Routes, Budget> = BTreeMap::new();
        let mut seen: HashSet<(String, Place)> = HashSet::new();
        for raw in std::mem::take(&mut self.raws) {
            let prefixes = match raw.node {
                Some(node) => self.prefixes(self.first(node), &mut known, &mut Vec::new()),
                None => vec![(String::new(), None)],
            };
            // The same route at a known path says more than `/…/books`.
            let is_known = |own: &String| !own.contains(HOLE);
            let known_one = prefixes.iter().any(|own| is_known(&own.0));
            for (prefix, top) in prefixes {
                if known_one && !is_known(&prefix) {
                    continue;
                }
                let mut path = path(&prefix, &raw.path, raw.routes);
                if path.starts_with(HOLE) {
                    path.insert(0, '/');
                }
                let label = format!("{} {path}", raw.word);
                if !seen.insert((label.clone(), raw.place.clone())) {
                    continue;
                }
                if !budgets.entry(raw.routes).or_default().item(label.len()) {
                    break;
                }
                found.routes.push(Route {
                    routes: raw.routes,
                    label,
                    place: raw.place.clone(),
                    file: raw.file,
                    way_in: top
                        .and_then(|top| makers.get(&top))
                        .map_or(raw.place.path.as_str(), |own| {
                            self.values.index.path_of(*own)
                        })
                        .to_owned(),
                    answer: raw.answer.clone(),
                });
            }
        }
        found.entries = std::mem::take(&mut self.entries);
        for (routes, budget) in budgets {
            let own = found.routes.iter().find(|own| own.routes == routes);
            let place = own.map(|own| Place::file(&own.place.path));
            let over = place.and_then(|place| budget.entry(routes.pattern(), place));
            found.over.extend(over);
        }
        found
    }

    /// The function that makes each router, else the first one that gets it.
    fn makers(&self) -> HashMap<usize, usize> {
        let mut own: Vec<(usize, bool, usize)> = Vec::new();
        for (key, node) in &self.keys {
            match key {
                Key::Made(function, _) => own.push((self.first(*node), false, *function)),
                Key::Parameter(function, _, _) => own.push((self.first(*node), true, *function)),
                Key::Field(..) | Key::Default => {}
            }
        }
        own.sort_unstable();
        own.dedup_by_key(|own| own.0);
        own.into_iter()
            .map(|(node, _, function)| (node, function))
            .collect()
    }

    /// The prefixes of a router: one for each way to it, with the outer
    /// router of this way.
    fn prefixes(
        &self,
        node: usize,
        known: &mut HashMap<usize, Vec<Way>>,
        open: &mut Vec<usize>,
    ) -> Vec<Way> {
        if let Some(own) = known.get(&node) {
            return own.clone();
        }
        if open.contains(&node) || open.len() > PREFIXES {
            return Vec::new();
        }
        open.push(node);
        let mut found: Vec<Way> = Vec::new();
        for (around, prefix) in &self.nodes[node].around {
            for (before, top) in self.prefixes(self.first(*around), known, open) {
                let own = path(&before, prefix, Routes::Chi);
                if found.len() < PREFIXES && !found.iter().any(|other| other.0 == own) {
                    found.push((own, top));
                }
            }
        }
        open.pop();
        if found.is_empty() {
            found.push((String::new(), Some(node)));
        }
        known.insert(node, found.clone());
        found
    }
}

/// A path below a prefix. chi and the routers of a prefix take a `/` at
/// the end away.
fn path(prefix: &str, path: &str, routes: Routes) -> String {
    let before = prefix.trim_end_matches('/');
    if before.is_empty() {
        let bare = !path.is_empty() && !path.contains('/') && !path.starts_with(HOLE);
        return if bare || (path.is_empty() && routes != Routes::Chi) {
            format!("/{path}")
        } else {
            path.to_owned()
        };
    }
    match path {
        "" => before.to_owned(),
        "/" if routes == Routes::Chi => before.to_owned(),
        // `example.com/books`: the host stays before the prefix.
        _ if routes == Routes::Http && !path.starts_with(['/', HOLE]) => {
            match path.split_once('/') {
                Some((host, rest)) => format!("{host}{before}/{rest}"),
                None => format!("{before}/{path}"),
            }
        }
        _ if path.starts_with('/') => format!("{before}{path}"),
        _ => format!("{before}/{path}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_below_a_prefix() {
        let of = |prefix, own, routes| path(prefix, own, routes);
        assert_eq!(of("/api/", "/books", Routes::Gin), "/api/books");
        assert_eq!(of("/api", "/", Routes::Chi), "/api");
        assert_eq!(of("/api", "/", Routes::Gin), "/api/");
        assert_eq!(of("", "/", Routes::Chi), "/");
        assert_eq!(of("", "books", Routes::Gin), "/books");
        assert_eq!(of("/v1", "a.example/x", Routes::Http), "a.example/v1/x");
    }
}
