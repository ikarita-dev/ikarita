//! The routes of an App that its own code calls: exact when the path is fixed and one route has that path, else approximate.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{
    FactKind, Facts, HOLE, Interface, Place, ReaderError, StableName, UsesFact, UsesTarget,
};

use super::part;
use super::steps::Asked;
use crate::address::{Passes, is_whole};
use crate::kinds::JS_FILE;
use crate::parse::JsFile;

/// The base that a client of the App can put before each path.
const BASE: &str = "/api";

/// How one segment of a route answers one of a path: the best is first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Fit {
    Same,
    /// The code gives a part of the segment: `/item-…`.
    Part,
    Dynamic,
    Rest,
}

fn fit(route: &str, path: &str) -> Option<Fit> {
    if route.starts_with("[...") || route.starts_with("[[...") {
        return Some(Fit::Rest);
    }
    if route.starts_with('[') {
        return Some(Fit::Dynamic);
    }
    match path.split_once(HOLE) {
        None => (route == path).then_some(Fit::Same),
        // Only a hole can be any word: it says nothing about a fixed one.
        Some(("", "")) => None,
        Some((start, rest)) => {
            let end = rest.rsplit_once(HOLE).map_or(rest, |(_, end)| end);
            let is_long = route.len() > start.len() + end.len();
            (is_long && route.starts_with(start) && route.ends_with(end)).then_some(Fit::Part)
        }
    }
}

fn segments(path: &str) -> Vec<&str> {
    path.split('/').filter(|own| !own.is_empty()).collect()
}

/// How a route answers a path; `None` when it does not.
fn fits(route: &str, path: &str) -> Option<Vec<Fit>> {
    let (route, path) = (segments(route), segments(path));
    let mut all = Vec::new();
    for (at, own) in route.iter().enumerate() {
        let Some(segment) = path.get(at) else {
            let is_optional = own.starts_with("[[...") && at == path.len();
            return is_optional.then(|| {
                all.push(Fit::Rest);
                all
            });
        };
        let found = fit(own, segment)?;
        all.push(found);
        if found == Fit::Rest {
            return Some(all);
        }
    }
    (route.len() == path.len()).then_some(all)
}

/// The one route that answers a path, and whether each segment is the same.
/// The rule of Next.js: a fixed segment wins over a dynamic one.
fn answer<'r>(routes: &[(&'r StableName, &'r str)], path: &str) -> Option<(&'r StableName, bool)> {
    let mut best: Option<(Vec<Fit>, BTreeSet<&StableName>)> = None;
    for (name, route) in routes {
        let Some(found) = fits(route, path) else {
            continue;
        };
        let order = best.as_ref().map(|(own, _)| found.cmp(own));
        match (order, &mut best) {
            (Some(Ordering::Greater), _) => {}
            (Some(Ordering::Equal), Some((_, names))) => {
                names.insert(name);
            }
            _ => best = Some((found, BTreeSet::from([*name]))),
        }
    }
    let (found, names) = best?;
    let one = names.first().copied().filter(|_| names.len() == 1)?;
    Some((one, found.iter().all(|own| *own == Fit::Same)))
}

/// The functions of the App that pass a path on, by name. Two functions with
/// one name prove nothing.
fn passes<'f>(files: &BTreeMap<&str, &'f JsFile>) -> BTreeMap<&'f str, Option<&'f Passes>> {
    let mut all: BTreeMap<&str, Option<&Passes>> = BTreeMap::new();
    for own in files.values().flat_map(|file| &file.passes) {
        all.entry(&own.name)
            .and_modify(|other| {
                if other.is_some_and(|other| other != own) {
                    *other = None;
                }
            })
            .or_insert(Some(own));
    }
    all
}

/// The path that a call asks, and whether a client can put a base before it.
fn asked(
    call: &crate::address::RouteCall,
    passes: &BTreeMap<&str, Option<&Passes>>,
) -> Option<(String, bool)> {
    match passes.get(call.name.as_str()) {
        Some(Some(own)) => Some((format!("{}{}", own.before, call.path), !own.whole)),
        _ if call.request => Some((call.path.clone(), !is_whole(&call.name))),
        _ => None,
    }
}

/// The starts of the name of a module of the App.
const OWN: [&str; 4] = [".", "@/", "~/", "#"];

/// The method of a call: from its name, else from its options.
fn method(file: &JsFile, call: &crate::address::RouteCall) -> Option<String> {
    let last = call.name.rsplit('.').next().unwrap_or_default();
    let own = match last {
        "get" | "useSWR" | "useSWRImmutable" => "GET",
        "post" => "POST",
        "put" => "PUT",
        "patch" => "PATCH",
        "del" | "delete" => "DELETE",
        _ => {
            let mut same = file.path_calls.iter().filter(|own| own.line == call.line);
            let own = same
                .next()
                .filter(|_| call.request && same.next().is_none());
            return own?.method.clone();
        }
    };
    Some(own.to_owned())
}

/// Adds one relation for each file, route and path, and gives each call; then the
/// calls whose address the map does not find.
pub(super) fn add(
    files: &BTreeMap<&str, &JsFile>,
    facts: &mut Facts,
) -> Result<(Vec<Asked>, Vec<Place>), ReaderError> {
    let mut calls = Vec::new();
    let mut missed = Vec::new();
    let own: BTreeSet<StableName> = files
        .keys()
        .map(|path| part(&JS_FILE, path))
        .collect::<Result<_, _>>()?;
    let routes: Vec<(&StableName, &str)> = facts
        .parts
        .iter()
        .filter(|part| own.contains(&part.name))
        .flat_map(|part| {
            let rest = part.entry_points.iter();
            rest.filter(|entry| entry.interface == Interface::Rest)
                .filter_map(|entry| Some((&part.name, entry.label.split_once(' ')?.1)))
        })
        .collect();
    let passes = passes(files);
    let mut found: BTreeMap<(StableName, StableName, String), (bool, Place)> = BTreeMap::new();
    let mut starts: BTreeSet<(StableName, String)> = BTreeSet::new();
    for (path, file) in files {
        let from = part(&JS_FILE, path)?;
        for call in &file.route_calls {
            let Some((asks, has_base)) = asked(call, &passes) else {
                // Another function of the App gets an address of the App.
                let own = file.taken.iter().find(|own| own.local == call.name);
                let is_own =
                    own.is_some_and(|own| OWN.iter().any(|start| own.module.starts_with(start)));
                let method = file.path_calls.iter().find(|own| own.line == call.line);
                if let Some((to, _)) = answer(&routes, &call.path).filter(|_| is_own)
                    && *to != from
                {
                    calls.push(Asked {
                        from: (*path).to_owned(),
                        line: call.line,
                        to: to.key().to_owned(),
                        exact: false,
                        method: method.and_then(|own| own.method.clone()),
                        is_guess: true,
                    });
                }
                continue;
            };
            let based = || {
                let whole = format!("{BASE}{asks}");
                let (to, _) = answer(&routes, &whole).filter(|_| has_base)?;
                Some((to, false, whole))
            };
            let plain = answer(&routes, &asks);
            let plain = plain.map(|(to, exact)| (to, exact && !asks.contains(HOLE), asks.clone()));
            let Some((to, exact, whole)) = plain.or_else(based) else {
                // An address of the App that the map does not find.
                if call.request && asks.starts_with('/') {
                    missed.push(Place::line(path, call.line));
                }
                continue;
            };
            let start = call.path.split(HOLE).next().unwrap_or_default();
            starts.insert((from.clone(), start.to_owned()));
            if *to == from {
                continue;
            }
            calls.push(Asked {
                from: (*path).to_owned(),
                line: call.line,
                to: to.key().to_owned(),
                exact,
                method: method(file, call),
                is_guess: false,
            });
            let place = Place::line(path, call.line);
            let own = found
                .entry((from.clone(), to.clone(), whole))
                .or_insert((exact, place.clone()));
            own.0 |= exact;
            if place < own.1 {
                own.1 = place;
            }
        }
        // A line whose address the reader knows is no gap.
        let is_known = |(line, name): &&(u32, String)| {
            let constants: Vec<_> = file
                .blocks
                .iter()
                .filter(|own| own.names.contains(name))
                .collect();
            file.path_calls.iter().any(|own| own.line == *line)
                || file.addresses.iter().any(|own| {
                    let holds = |block: &crate::blocks::Block| {
                        (block.first..=block.last).contains(&own.line)
                    };
                    own.line == *line || constants.iter().any(|own| holds(own))
                })
        };
        let blind = file.blind.iter().filter(|own| !is_known(own));
        missed.extend(blind.map(|(line, _)| Place::line(path, *line)));
    }
    let uses = found
        .into_iter()
        .map(|((from, to, name), (exact, place))| UsesFact {
            from,
            target: UsesTarget::Part(to),
            fact: if exact {
                FactKind::CallsRoute
            } else {
                FactKind::Calls
            },
            name: Some(name),
            place,
        });
    facts.uses.extend(uses);
    // The core joins the other calls: this reader found the route of these.
    facts
        .path_calls
        .retain(|call| !starts.contains(&(call.from.clone(), call.path.clone())));
    Ok((calls, missed))
}

#[cfg(test)]
mod tests {
    use ikarita_model::StableName;

    use super::{answer, part};
    use crate::kinds::JS_FILE;

    #[test]
    fn the_route_that_answers_a_path() {
        let all = [
            "/api/teams",
            "/api/teams/[slug]",
            "/api/teams/[slug]/members",
            "/api/teams/[slug]/events",
            "/api/teams/[slug]/sessions",
            "/api/teams/new",
            "/api/auth/[...all]",
        ];
        let names: Vec<StableName> = all
            .iter()
            .map(|path| part(&JS_FILE, path.trim_start_matches('/')).expect("a name"))
            .collect();
        let routes: Vec<(&StableName, &str)> = names.iter().zip(all).collect();
        let found =
            |path: &str| answer(&routes, path).map(|(name, exact)| (name.key().to_owned(), exact));
        let one = |path: &str, exact: bool| Some((path.to_owned(), exact));
        assert_eq!(found("/api/teams/"), one("api/teams", true));
        assert_eq!(found("/api/teams/new"), one("api/teams/new", true));
        assert_eq!(found("/api/teams/…"), one("api/teams/[slug]", false));
        assert_eq!(
            found("/api/teams/…/members"),
            one("api/teams/[slug]/members", false)
        );
        assert_eq!(found("/api/auth/a/b"), one("api/auth/[...all]", false));
        // The code can call one of two: the map says nothing.
        assert_eq!(found("/api/teams/…/…s"), None);
        assert_eq!(found("/api/teams/…/other"), None);
    }
}
