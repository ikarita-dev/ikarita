//! The join by a shared name (07e, D78): each binding fact of the code
//! becomes zero, one or more facts with `to`, by the candidates of its
//! name, the top parts that run its code (D136) and their Wrangler
//! folders.

use std::collections::{BTreeSet, HashMap, VecDeque};

use ikarita_model::{
    FactKind, NotLookedFor, PartFact, SharedName, SharedNameType, StableName, StoreKind, UsesTarget,
};

use crate::merge::Use;
use crate::run::ReaderFacts;

/// The text of the entry of a binding fact with no candidate (07e).
pub(crate) const NO_DATA_STORE: &str = "binding names with no data store in a Wrangler file";

/// The facts "uses" after the join, and the entries of `notLookedFor` of
/// the join.
pub(crate) fn joined_uses(all: &[ReaderFacts]) -> (Vec<Use>, Vec<NotLookedFor>) {
    let join = Join::new(all);
    // The top parts that run the code of each top part, and the targets
    // of each top part and name, each computed one time.
    let mut runners: HashMap<&StableName, BTreeSet<&StableName>> = HashMap::new();
    let mut targets: HashMap<(&StableName, &SharedName), BTreeSet<StableName>> = HashMap::new();
    let mut uses = Vec::new();
    let mut entries = Vec::new();
    for fact in all.iter().flat_map(|facts| &facts.facts.uses) {
        match &fact.target {
            UsesTarget::Part(to) => uses.push(Use {
                from: fact.from.clone(),
                to: to.clone(),
                fact: fact.fact,
                place: fact.place.clone(),
                name: None,
            }),
            UsesTarget::Shared(shared) => {
                let top = join.top(&fact.from);
                let targets = targets.entry((top, shared)).or_insert_with(|| {
                    let runners = runners.entry(top).or_insert_with(|| join.runners(top));
                    join.targets(runners, shared)
                });
                if targets.is_empty() {
                    entries.push(NotLookedFor {
                        text: NO_DATA_STORE.to_owned(),
                        place: Some(fact.place.clone()),
                    });
                }
                uses.extend(targets.iter().map(|to| Use {
                    from: fact.from.clone(),
                    to: to.clone(),
                    fact: FactKind::Binding,
                    place: fact.place.clone(),
                    name: Some(shared.name.clone()),
                }));
            }
        }
    }
    (uses, entries)
}

#[cfg(test)]
thread_local! {
    /// How many times `targets` ran on this thread.
    static TARGETS_COMPUTED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// One candidate: the part that carries the shared name, and the folder
/// of its place.
struct Candidate<'a> {
    part: &'a StableName,
    folder: &'a str,
}

struct Join<'a> {
    parts: HashMap<&'a StableName, &'a PartFact>,
    /// The candidates of each (type, kind, name).
    candidates: HashMap<(SharedNameType, StoreKind, &'a str), Vec<Candidate<'a>>>,
    /// The crates that use each crate in the Cargo graph, directly.
    users: HashMap<&'a StableName, Vec<&'a StableName>>,
}

/// The folder of a path: `.` for a file in the root folder.
fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or(".", |(folder, _)| folder)
}

/// True when the folder `upper` is at or above the folder `lower` (07e).
fn at_or_above(upper: &str, lower: &str) -> bool {
    upper == lower
        || upper == "."
        || lower
            .strip_prefix(upper)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// The number of names of a folder: 0 for `.`.
fn depth(folder: &str) -> usize {
    if folder == "." {
        0
    } else {
        folder.split('/').count()
    }
}

impl<'a> Join<'a> {
    fn new(all: &'a [ReaderFacts]) -> Self {
        let mut parts = HashMap::new();
        let mut candidates: HashMap<_, Vec<Candidate>> = HashMap::new();
        for part in all.iter().flat_map(|facts| &facts.facts.parts) {
            parts.insert(&part.name, part);
            for shared in &part.shared_names {
                candidates
                    .entry((shared.name_type, shared.kind, shared.name.as_str()))
                    .or_default()
                    .push(Candidate {
                        part: &part.name,
                        folder: folder_of(&shared.place.path),
                    });
            }
        }
        let mut users: HashMap<&StableName, Vec<&StableName>> = HashMap::new();
        for fact in all.iter().flat_map(|facts| &facts.facts.uses) {
            if let (FactKind::CargoDependency, UsesTarget::Part(to)) = (fact.fact, &fact.target) {
                users.entry(to).or_default().push(&fact.from);
            }
        }
        Join {
            parts,
            candidates,
            users,
        }
    }

    /// The top part of a part: the part of level 1 that contains it. Stops
    /// after as many steps as there are parts, so a cycle cannot loop.
    fn top(&self, name: &'a StableName) -> &'a StableName {
        let mut top = name;
        for _ in 0..=self.parts.len() {
            match self.parts.get(top).and_then(|part| part.parent.as_ref()) {
                Some(parent) => top = parent,
                None => break,
            }
        }
        top
    }

    /// The top parts that run the code of the top part `top`: it, and each
    /// crate that uses it in the Cargo graph, directly or through other
    /// crates (D136).
    fn runners(&self, top: &'a StableName) -> BTreeSet<&'a StableName> {
        let mut found = BTreeSet::from([top]);
        let mut queue = VecDeque::from([top]);
        while let Some(next) = queue.pop_front() {
            for user in self.users.get(next).into_iter().flatten() {
                if found.insert(user) {
                    queue.push_back(user);
                }
            }
        }
        found
    }

    /// The parts that a binding fact with the name `shared` uses, in byte
    /// order, each one time (07e, steps 1, 4, 5 and 6), from the top parts
    /// that run its code (step 3).
    fn targets(
        &self,
        runners: &BTreeSet<&'a StableName>,
        shared: &SharedName,
    ) -> BTreeSet<StableName> {
        #[cfg(test)]
        TARGETS_COMPUTED.with(|count| count.set(count.get() + 1));
        let key = (shared.name_type, shared.kind, shared.name.as_str());
        let Some(candidates) = self.candidates.get(&key) else {
            return BTreeSet::new();
        };
        let mut folders: BTreeSet<&str> = BTreeSet::new();
        for runner in runners {
            let Some(own) = self.parts.get(runner).and_then(|part| part.folder.as_ref()) else {
                continue;
            };
            let deepest = candidates
                .iter()
                .map(|candidate| candidate.folder)
                .filter(|folder| at_or_above(folder, own.as_str()))
                .max_by_key(|folder| depth(folder));
            folders.extend(deepest);
        }
        candidates
            .iter()
            .filter(|candidate| folders.is_empty() || folders.contains(candidate.folder))
            .map(|candidate| candidate.part.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests;
