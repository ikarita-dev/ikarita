//! Which code files an App keeps (19b, "What is left out", "An import
//! brings a file back", "One-time helpers"; D223): the reasons by the path
//! and by the text, the files that an import of kept code brings back,
//! and the one-time helpers that only a script reaches.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use ikarita_model::LeftOutReason;

use crate::apps::{Apps, Owner, Source};
use crate::child::Read;
use crate::leave::{self, comes_back};
use crate::paths::{folder_of, is_source, upward};
use crate::scan::Repo;

/// One code file of an App, or a loose one: its App and its reason by
/// the path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Code {
    pub app: Option<usize>,
    pub reason: Option<LeftOutReason>,
}

/// The code files and component files that are not in a crate or a Go
/// module, by path.
pub(crate) fn plan(repo: &Repo<'_>, apps: &Apps) -> BTreeMap<String, Code> {
    let mut plan = BTreeMap::new();
    for path in repo.files.iter().filter(|path| is_source(path)) {
        let (app, place) = match apps.owner(repo, path) {
            Owner::Crate(_) => continue,
            Owner::App(at) => {
                let app = &apps.list[at];
                let place = leave::Place {
                    base: app.folder.as_str(),
                    website: app.source == Source::Website,
                    configuration: folder_of(path) == app.folder,
                };
                (Some(at), place)
            }
            Owner::Loose => {
                let holder = upward(folder_of(path)).find(|up| repo.packages.contains_key(up));
                let place = leave::Place {
                    base: holder.unwrap_or("."),
                    website: false,
                    configuration: holder == Some(folder_of(path)),
                };
                (None, place)
            }
        };
        let reason = leave::by_path(path, place);
        plan.insert(path.clone(), Code { app, reason });
    }
    plan
}

/// True when the reader parses the file: it is kept by its path, or an
/// import can bring it back.
pub(crate) fn needs_parse(code: &Code) -> bool {
    code.reason.is_none_or(comes_back)
}

/// The final status of each code file of an App.
#[derive(Clone, Debug, Default)]
pub(crate) struct Status {
    pub kept: HashSet<String>,
    pub left: HashMap<String, LeftOutReason>,
}

/// The status of each code file of an App, from the plan, the reads, the
/// imports between files and the entry files of each App.
pub(crate) fn status(
    plan: &BTreeMap<String, Code>,
    reads: &HashMap<String, Read>,
    edges: &HashMap<String, Vec<String>>,
    entries: &HashSet<String>,
) -> Status {
    let mut status = Status::default();
    let mut sources: Vec<&str> = Vec::new();
    for (path, code) in plan {
        let by_text = match reads.get(path) {
            Some(Read::Minified) => Some(LeftOutReason::Minified),
            Some(Read::File {
                generated: true, ..
            }) => Some(LeftOutReason::Generated),
            _ => None,
        };
        let reason = code.reason.or(by_text);
        if matches!(
            reason,
            Some(LeftOutReason::Scripts | LeftOutReason::Configuration)
        ) {
            sources.push(path);
        }
        if code.app.is_none() {
            continue;
        }
        match reason {
            Some(reason) if !(entries.contains(path) && comes_back(reason)) => {
                status.left.insert(path.clone(), reason);
            }
            _ => {
                status.kept.insert(path.clone());
            }
        }
    }
    // An import of kept code brings back a file of the same App.
    let app_of = |path: &str| plan.get(path).and_then(|code| code.app);
    let mut queue: VecDeque<String> = status.kept.iter().cloned().collect();
    while let Some(path) = queue.pop_front() {
        for next in edges.get(&path).into_iter().flatten() {
            let back = status
                .left
                .get(next)
                .is_some_and(|reason| comes_back(*reason))
                && app_of(next).is_some()
                && app_of(next) == app_of(&path);
            if back {
                status.left.remove(next);
                status.kept.insert(next.clone());
                queue.push_back(next.clone());
            }
        }
    }
    // The one-time helpers: what a left-out script or configuration file
    // reaches, and no other kept code reaches.
    let sources: Vec<&str> = sources
        .into_iter()
        .filter(|path| !status.kept.contains(*path))
        .collect();
    let scripts = reach(sources.iter().copied(), edges, |_| true);
    let starts = status
        .kept
        .iter()
        .filter(|path| !scripts.contains(path.as_str()) || entries.contains(*path))
        .map(String::as_str);
    let reached = reach(starts, edges, |path| status.kept.contains(path));
    let helpers: Vec<String> = scripts
        .iter()
        .filter(|path| status.kept.contains(**path) && !reached.contains(**path))
        .map(|path| (*path).to_owned())
        .collect();
    for path in helpers {
        status.kept.remove(&path);
        status.left.insert(path, LeftOutReason::Helpers);
    }
    status
}

/// The files that the starts reach by imports, with the starts, through
/// the files that `through` accepts.
fn reach<'a>(
    starts: impl Iterator<Item = &'a str>,
    edges: &'a HashMap<String, Vec<String>>,
    through: impl Fn(&str) -> bool,
) -> HashSet<&'a str> {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut queue: VecDeque<&str> = VecDeque::new();
    for start in starts {
        if seen.insert(start) {
            queue.push_back(start);
        }
    }
    while let Some(path) = queue.pop_front() {
        for next in edges.get(path).into_iter().flatten() {
            if through(next) && seen.insert(next.as_str()) {
                queue.push_back(next.as_str());
            }
        }
    }
    seen
}

#[cfg(test)]
mod tests;
