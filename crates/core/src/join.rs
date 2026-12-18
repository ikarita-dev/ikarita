//! The join by a shared name (07e, D78): each binding fact of the code
//! becomes zero, one or more facts with `to`, by the candidates of its
//! name, the top parts that run its code (D136), the Wrangler files whose
//! Worker they are (D361), and else their Wrangler folders.

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use ikarita_model::{
    FactKind, Kind, NotLookedFor, PartFact, SharedName, SharedNameType, StableName, UsesTarget,
};

use crate::merge::Use;
use crate::run::ReaderFacts;
use crate::served::Parts;

/// The text of the entry of a binding fact with no candidate (07e).
pub(crate) const NO_DATA_STORE: &str = "binding names with no data store in a Wrangler file";

/// The facts "uses" after the join, and the entries of `notLookedFor` of
/// the join. `files` are the files of the tree.
pub(crate) fn joined_uses(all: &[ReaderFacts], files: &[String]) -> (Vec<Use>, Vec<NotLookedFor>) {
    let join = Join::new(all, files);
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
                name: fact.name.clone(),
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

/// One candidate: the part that carries the shared name, and the file and
/// the folder of its place.
struct Candidate<'a> {
    part: &'a StableName,
    file: &'a str,
    folder: &'a str,
}

struct Join<'a> {
    parts: HashMap<&'a StableName, &'a PartFact>,
    /// The candidates of each (type, kind, name).
    candidates: HashMap<(SharedNameType, &'a Kind, &'a str), Vec<Candidate<'a>>>,
    /// The apps that depend on each app by a manifest, directly.
    users: HashMap<&'a StableName, Vec<&'a StableName>>,
    /// The Wrangler files whose Worker is each top part (D361).
    workers: HashMap<&'a StableName, BTreeSet<&'a str>>,
    /// The Wrangler files that have a Worker.
    with_worker: HashSet<&'a str>,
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
    fn new(all: &'a [ReaderFacts], files: &[String]) -> Self {
        let mut parts = HashMap::new();
        let mut candidates: HashMap<_, Vec<Candidate>> = HashMap::new();
        for part in all.iter().flat_map(|facts| &facts.facts.parts) {
            parts.insert(&part.name, part);
            for shared in &part.shared_names {
                candidates
                    .entry((shared.name_type, &shared.kind, shared.name.as_str()))
                    .or_default()
                    .push(Candidate {
                        part: &part.name,
                        file: &shared.place.path,
                        folder: folder_of(&shared.place.path),
                    });
            }
        }
        let mut users: HashMap<&StableName, Vec<&StableName>> = HashMap::new();
        for fact in all.iter().flat_map(|facts| &facts.facts.uses) {
            if let (true, UsesTarget::Part(to)) = (fact.fact.is_dependency(), &fact.target) {
                users.entry(to).or_default().push(&fact.from);
            }
        }
        let (workers, with_worker) = workers(all, files);
        Join {
            parts,
            candidates,
            users,
            workers,
            with_worker,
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
    /// app that depends on it by a manifest, directly or through other
    /// apps (D136).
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
        let key = (shared.name_type, &shared.kind, shared.name.as_str());
        let Some(candidates) = self.candidates.get(&key) else {
            return BTreeSet::new();
        };
        // Step 4: the Wrangler files whose Worker is the top part (D361);
        // for a top part with none, the folder rule over the files with no
        // Worker.
        let mut files: BTreeSet<&str> = BTreeSet::new();
        let mut folders: BTreeSet<&str> = BTreeSet::new();
        for runner in runners {
            if let Some(own) = self.workers.get(runner) {
                files.extend(own.iter().copied());
                continue;
            }
            let Some(own) = self.parts.get(runner).and_then(|part| part.folder.as_ref()) else {
                continue;
            };
            let deepest = candidates
                .iter()
                .filter(|candidate| !self.with_worker.contains(candidate.file))
                .map(|candidate| candidate.folder)
                .filter(|folder| at_or_above(folder, own.as_str()))
                .max_by_key(|folder| depth(folder));
            folders.extend(deepest);
        }
        // Step 5: the candidates of those files; when there is none, all
        // candidates (D136).
        let chosen: BTreeSet<StableName> = candidates
            .iter()
            .filter(|candidate| {
                files.contains(candidate.file)
                    || (!self.with_worker.contains(candidate.file)
                        && folders.contains(candidate.folder))
            })
            .map(|candidate| candidate.part.clone())
            .collect();
        if !chosen.is_empty() {
            return chosen;
        }
        candidates
            .iter()
            .map(|candidate| candidate.part.clone())
            .collect()
    }
}

/// The Wrangler files of each top part, and the files with a Worker.
type Workers<'a> = (HashMap<&'a StableName, BTreeSet<&'a str>>, HashSet<&'a str>);

/// The Worker of each Wrangler file (07e, D361): the top part of the part
/// that owns the `main` of a scope, else of the App above the folder of
/// `main`, as for a job (D281). A file with no `main`, or whose `main` has
/// no App above it, has no Worker.
fn workers<'a>(all: &'a [ReaderFacts], files: &[String]) -> Workers<'a> {
    let mut workers: HashMap<&StableName, BTreeSet<&str>> = HashMap::new();
    let mut with_worker = HashSet::new();
    let mains: Vec<_> = all.iter().flat_map(|facts| &facts.facts.mains).collect();
    if mains.is_empty() {
        return (workers, with_worker);
    }
    let parts = Parts::new(all);
    let listed: HashSet<&str> = files.iter().map(String::as_str).collect();
    for fact in mains {
        let owner = listed
            .contains(fact.main.as_str())
            .then(|| parts.owners.get(fact.main.as_str()).copied())
            .flatten();
        let Some(found) = owner.or_else(|| {
            parts
                .app_above(folder_of(&fact.main), false)
                .map(|app| &app.name)
        }) else {
            continue;
        };
        workers
            .entry(parts.top(found))
            .or_default()
            .insert(fact.file.as_str());
        with_worker.insert(fact.file.as_str());
    }
    (workers, with_worker)
}

#[cfg(test)]
mod main_tests;
#[cfg(test)]
mod tests;
