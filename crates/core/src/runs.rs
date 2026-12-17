//! The join of a job (21c, "The relations of a job"; D281): each
//! `RunsFact` names the `main` of a Worker and a handler, and the core
//! finds the part that runs the job, as the join of a served folder finds
//! the Worker (19d).

use std::collections::HashSet;

use ikarita_model::{FactKind, Interface, NotLookedFor, StableName};

use crate::merge::Use;
use crate::run::ReaderFacts;
use crate::served::{Parts, folder_of};

/// The text of the entry of a job whose code no part holds (21c).
pub(crate) const NO_CODE: &str = "jobs whose code is not on the map";

/// The facts "uses" `runs` of the jobs, and the entries of the jobs whose
/// code is not on the map. `files` are the files of the tree.
pub(crate) fn runs_uses(all: &[ReaderFacts], files: &[String]) -> (Vec<Use>, Vec<NotLookedFor>) {
    let parts = Parts::new(all);
    let listed: HashSet<&str> = files.iter().map(String::as_str).collect();
    let mut uses = Vec::new();
    let mut entries = Vec::new();
    for fact in all.iter().flat_map(|facts| &facts.facts.runs) {
        // 1. The part that owns `main`, else the App above it.
        let owner = listed
            .contains(fact.main.as_str())
            .then(|| parts.owners.get(fact.main.as_str()).copied())
            .flatten();
        let Some(found) = owner.or_else(|| {
            parts
                .app_above(folder_of(&fact.main), false)
                .map(|app| &app.name)
        }) else {
            entries.push(NotLookedFor {
                text: NO_CODE.to_owned(),
                place: Some(fact.place.clone()),
            });
            continue;
        };
        // 2. The one part of its App with the entry point of the handler.
        let app = parts.top(found);
        let mut handlers: Vec<&StableName> = parts
            .by_name
            .values()
            .filter(|part| parts.top(&part.name) == app)
            .filter(|part| {
                part.entry_points.iter().any(|entry| {
                    entry.interface == Interface::Worker && entry.label == fact.handler
                })
            })
            .map(|part| &part.name)
            .collect();
        handlers.sort();
        let to = match handlers.as_slice() {
            [one] => *one,
            _ => found,
        };
        // 3. The job uses the code that it runs (D14).
        uses.push(Use {
            from: fact.job.clone(),
            to: to.clone(),
            fact: FactKind::Runs,
            place: fact.place.clone(),
            name: Some(fact.handler.clone()),
        });
    }
    (uses, entries)
}

#[cfg(test)]
mod tests;
