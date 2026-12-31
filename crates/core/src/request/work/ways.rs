//! Where the requests come in and the files that they pass, in an App whose folders have no fixed names (33c): for the picture inside its folders.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use ikarita_model::Stop;

use crate::flow::path_of;
use crate::run::ReaderFacts;

/// The files of the requests, by their paths.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Requests {
    /// Each file that joins routers, with the files that answer and the
    /// addresses of each one.
    pub ways: BTreeMap<String, BTreeMap<String, BTreeSet<String>>>,
    /// The files with the routes that each of these files joins.
    pub places: BTreeMap<String, BTreeSet<String>>,
    /// The same with the file that has each address between the two, for a
    /// language where it often is neither: `routes.go` runs `api.go`, which
    /// runs `feed_handlers.go` (33i, "Go").
    pub by_place: BTreeMap<String, BTreeMap<String, BTreeSet<String>>>,
    /// The files that a request passes, or can pass.
    pub passed: BTreeSet<String>,
}

/// Adds an address that one file hands on to another one.
fn hand_on(found: &mut Requests, (from, to): (&String, &String), path: &str) {
    if from != to {
        let ways = found.by_place.entry(from.clone()).or_default();
        let urls = ways.entry(to.clone()).or_default();
        urls.insert(path.to_owned());
    }
}

pub(super) fn requests(all: &[ReaderFacts]) -> Requests {
    let mut found = Requests::default();
    for facts in all.iter().map(|own| &own.facts).filter(|own| own.can_reach) {
        let mut next: HashMap<&Stop, Vec<&Stop>> = HashMap::new();
        for step in &facts.steps {
            next.entry(&step.from).or_default().push(&step.to);
        }
        let mut front: Vec<&Stop> = Vec::new();
        for own in &facts.passes {
            hand_on(&mut found, (&own.from, &own.to), &own.path);
            found.passed.extend([own.from.clone(), own.to.clone()]);
        }
        for start in &facts.starts {
            let answer = start.to.as_ref().map_or(&start.place.path, |to| &to.path);
            let ways = found.ways.entry(start.way_in.clone()).or_default();
            let urls = ways.entry(answer.clone()).or_default();
            urls.insert(path_of(&start.label).to_owned());
            let place = &start.place.path;
            let path = path_of(&start.label);
            // The reader says which files are between the two.
            if facts.passes.is_empty() {
                hand_on(&mut found, (&start.way_in, place), path);
            }
            hand_on(&mut found, (place, answer), path);
            let places = found.places.entry(start.way_in.clone()).or_default();
            places.insert(start.place.path.clone());
            found.passed.insert(start.way_in.clone());
            found.passed.insert(start.place.path.clone());
            front.extend(&start.to);
        }
        let mut seen: HashSet<&Stop> = HashSet::new();
        while let Some(stop) = front.pop() {
            if seen.insert(stop) {
                front.extend(next.get(stop).into_iter().flatten().copied());
            }
        }
        found
            .passed
            .extend(seen.into_iter().map(|stop| stop.path.clone()));
    }
    found
}
