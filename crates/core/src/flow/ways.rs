//! The ways in of an App (33k): the files that put addresses into an app that
//! a program starts, the one with the most URLs first.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{RouteStart, StableName, WayInFact};

use super::asks::Graph;
use super::source::{Source, inside};
use super::texts::{count, path_of, way_line};
use super::{Column, FlowBox};

/// One box where a request comes in.
pub(super) struct Way {
    /// The folder or the file directly in `src/`.
    pub name: String,
    /// The box whose app it starts too.
    runs: Option<String>,
}

/// The ways in, by the facts of the reader; with none, the one that joins
/// the most routes.
pub(super) fn ways(
    app: &StableName,
    known: &[WayInFact],
    starts: &[&RouteStart],
    source: &Source,
) -> Vec<Way> {
    let mut urls: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    let mut routes: BTreeMap<String, usize> = BTreeMap::new();
    for start in starts {
        if let Some(name) = source.child(&start.way_in) {
            urls.entry(name.clone())
                .or_default()
                .insert(path_of(&start.label));
            *routes.entry(name).or_default() += 1;
        }
    }
    let mut found: BTreeMap<String, Option<String>> = BTreeMap::new();
    for own in known.iter().filter(|own| own.app == *app) {
        let Some(name) = source.child(&own.path) else {
            continue;
        };
        // A way in with no address of its own says nothing here.
        if urls.contains_key(&name) {
            let runs = own.runs.as_deref().and_then(|path| source.child(path));
            let runs = runs.filter(|runs| *runs != name);
            let entry = found.entry(name).or_default();
            *entry = entry.take().or(runs);
        }
    }
    if found.is_empty() {
        let most = routes
            .into_iter()
            .max_by_key(|(name, count)| (*count, Reverse(name.clone())));
        found.extend(most.map(|(name, _)| (name, None)));
    }
    let mut ways: Vec<Way> = found
        .into_iter()
        .map(|(name, runs)| Way { name, runs })
        .collect();
    ways.sort_by_key(|way| Reverse(urls.get(&way.name).map_or(0, BTreeSet::len)));
    ways
}

/// The folder that holds all the code that a request of the main way in
/// reaches: the deepest one. None when the reader does not know the ways in.
pub(super) fn main_folder(
    app: &StableName,
    known: &[WayInFact],
    starts: &[&RouteStart],
    graph: &Graph,
) -> Option<String> {
    let known = known.iter().filter(|own| own.app == *app);
    let known: BTreeSet<&str> = known.map(|own| own.path.as_str()).collect();
    let mut ways: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for start in starts.iter().filter(|own| known.contains(&*own.way_in)) {
        let urls = ways.entry(&start.way_in).or_default();
        urls.insert(path_of(&start.label));
    }
    let main = ways
        .iter()
        .max_by_key(|(way, urls)| (urls.len(), Reverse(**way)))?;
    let own = starts.iter().filter(|start| start.way_in == **main.0);
    let reached = graph.reached(own.filter_map(|start| start.to.as_ref()));
    let folder = |path: &str| path.rsplit_once('/').map(|(folder, _)| folder.to_owned());
    let mut found = folder(main.0)?;
    for stop in reached {
        while inside(&found, &stop.path).is_none() {
            found = folder(&found)?;
        }
    }
    Some(found)
}

/// The folders at the top that answer addresses outside the frame: `4 URLs`.
pub(super) fn other_programs(
    starts: &[&RouteStart],
    home: &str,
    frame: &str,
) -> BTreeMap<String, String> {
    let mut tops: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for start in starts {
        let answer = start.to.as_ref().map_or(&start.place.path, |to| &to.path);
        if inside(frame, answer).is_none()
            && let Some((top, _)) = inside(home, answer).and_then(|own| own.split_once('/'))
        {
            tops.entry(top).or_default().insert(path_of(&start.label));
        }
    }
    let words =
        |(top, urls): (&str, BTreeSet<&str>)| (top.to_owned(), count(urls.len(), "URL", "URLs"));
    tops.into_iter().map(words).collect()
}

/// Writes on each way in which URLs come in there.
pub(super) fn name_ways(
    boxes: &mut BTreeMap<String, FlowBox>,
    ways: &[Way],
    starts: &[&RouteStart],
    source: &Source,
    has_gap: bool,
) {
    for way in ways {
        let mut own = starts.to_vec();
        own.retain(|start| source.child(&start.way_in).as_ref() == Some(&way.name));
        let Some(item) = boxes.get_mut(&way.name) else {
            continue;
        };
        item.lines.insert(0, way_line(&own, has_gap));
        if let Some(runs) = &way.runs {
            item.lines.insert(1, format!("runs {runs} too"));
        }
    }
}

/// The boxes that answer the requests of each way in.
pub(super) fn answered(
    boxes: &BTreeMap<String, FlowBox>,
    ways: &[Way],
    starts: &[&RouteStart],
    source: &Source,
) -> BTreeSet<(String, String)> {
    let answers: BTreeSet<&String> = boxes
        .iter()
        .filter(|(_, item)| item.urls > 0 && item.column == Column::Answers)
        .map(|(name, _)| name)
        .collect();
    if let [way] = ways {
        let all = answers.into_iter();
        return all.map(|name| (way.name.clone(), name.clone())).collect();
    }
    let pair = |start: &&RouteStart| {
        let answer = start.to.as_ref().map_or(&start.place.path, |to| &to.path);
        let (from, to) = (source.child(&start.way_in)?, source.child(answer)?);
        let is_way = ways.iter().any(|way| way.name == from);
        (is_way && answers.contains(&to)).then_some((from, to))
    };
    starts.iter().filter_map(pair).collect()
}
