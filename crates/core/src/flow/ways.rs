//! The ways in of an App (33k): the files that put addresses into an app that
//! a program starts, the one with the most URLs first.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{RouteStart, StableName, WayInFact};

use super::source::Source;
use super::texts::{path_of, way_line};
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
