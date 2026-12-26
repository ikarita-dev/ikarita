//! The Apps whose picture comes from the steps of their reader (33c).

use std::collections::BTreeMap;

use ikarita_model::{Map, RouteStart, StableName};

use super::Flow;
use super::asks::Graph;
use super::facts::flow;
use crate::request::{app_of, apps_that_answer};
use crate::run::ReaderFacts;
use crate::tree::TreeFacts;

/// The flows of the Apps whose reader follows the code of a request with no
/// fixed names, by App.
pub(crate) fn flows(map: &Map, all: &[ReaderFacts], listed: &TreeFacts) -> Vec<Flow> {
    let mut flows = Vec::new();
    // The picture of these Apps has their request (33a).
    let answering = apps_that_answer(map);
    for reader in all.iter().filter(|reader| reader.facts.can_reach) {
        let mut starts: BTreeMap<&StableName, Vec<&RouteStart>> = BTreeMap::new();
        for start in &reader.facts.starts {
            let app = app_of(map, &start.owner);
            if let Some(app) = app.filter(|app| !answering.contains(&&app.name)) {
                starts.entry(&app.name).or_default().push(start);
            }
        }
        if starts.is_empty() {
            continue;
        }
        let graph = Graph::new(&reader.facts.steps);
        for (app, starts) in starts {
            flows.extend(flow(map, reader, listed, &graph, app, &starts));
        }
    }
    flows
}
