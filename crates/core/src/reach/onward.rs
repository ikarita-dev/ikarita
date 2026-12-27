//! What the code of a file asks, also through the files after it (33i): the sure steps of the readers, with the tables and the services of each function.

use std::collections::HashMap;

use ikarita_model::{StableName, TableAccess};

use super::{Graph, Uses, WayUse};

/// The sure steps between the functions, and what each function asks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Onward {
    /// The functions of each file.
    files: HashMap<String, Vec<usize>>,
    paths: Vec<String>,
    next: Vec<Vec<usize>>,
    asks: Vec<Vec<Ask>>,
}

/// One table or one service that a function asks for sure.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Ask {
    Table(String, TableAccess),
    Service(StableName),
}

impl Onward {
    pub(super) fn of(graph: &Graph, uses: &[Uses]) -> Self {
        let mut found = Onward::default();
        for (at, stop) in graph.stops.iter().enumerate() {
            found.paths.push(stop.path.clone());
            found.files.entry(stop.path.clone()).or_default().push(at);
            // The code around a function does not run it (35a).
            let runs = |to: usize| !stop.is_whole() || graph.stops[to].is_whole();
            let next = graph.next[at].iter();
            let next = next.filter(|(to, sure)| *sure && runs(*to));
            found.next.push(next.map(|(to, _)| *to).collect());
            let own = uses.iter().flat_map(|own| own.sure_at(stop));
            let own = own.filter_map(|own| match own {
                WayUse::Reads(name) => Some(Ask::Table(name.clone(), TableAccess::Read)),
                WayUse::Writes(name) => Some(Ask::Table(name.clone(), TableAccess::Write)),
                WayUse::Calls(name) => Some(Ask::Service(name.clone())),
                _ => None,
            });
            found.asks.push(own.collect());
        }
        found
    }

    /// What these files ask, with the file that asks it.
    pub(crate) fn asks<'a>(
        &'a self,
        files: impl Iterator<Item = &'a str>,
    ) -> Vec<(&'a str, &'a Ask)> {
        let mut front: Vec<usize> = files
            .filter_map(|path| self.files.get(path))
            .flatten()
            .copied()
            .collect();
        let mut seen = vec![false; self.paths.len()];
        let mut found = Vec::new();
        while let Some(at) = front.pop() {
            if std::mem::replace(&mut seen[at], true) {
                continue;
            }
            found.extend(
                self.asks[at]
                    .iter()
                    .map(|own| (self.paths[at].as_str(), own)),
            );
            front.extend(&self.next[at]);
        }
        found.sort_unstable();
        found.dedup();
        found
    }
}
