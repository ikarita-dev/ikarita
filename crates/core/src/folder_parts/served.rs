//! The static folder of a Go or Rust program and of a Worker (28a, "The second release"): one part inside the App that serves it, when the folder is in the repository, holds no code and is not a website of its own (D715).
//!
//! A reader gives only the folder that the code or the Wrangler file names:
//! whether a website of another reader is there depends on all the parts.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use ikarita_model::repo_path::{file_name, in_folder, is_skipped};
use ikarita_model::{
    Fact, FactName, Folder, PartFact, Place, Role, STATIC_FOLDER, ServedFact, StableName,
};

use super::is_static;
use crate::hosted::rename;
use crate::run::ReaderFacts;
use crate::served::{Parts, at_or_above, depth, is_website};

/// The names of the folders that a build of a website writes.
const BUILT: [&str; 3] = ["dist", "build", "out"];

/// One static folder to make.
struct Made {
    path: String,
    /// The App that contains it.
    parent: StableName,
    /// The folder part of the same path that it takes the place of (D501).
    replaces: Option<StableName>,
    served_at: Option<String>,
    file: String,
}

/// Adds the static folder of each served folder that needs one.
pub(crate) fn add_served(all: &mut [ReaderFacts], files: &[String]) {
    super::held::add_held(all, files);
    if all.iter().all(|facts| facts.facts.served.is_empty()) {
        return;
    }
    let made = made(all, files);
    for item in made {
        let Ok(name) = StableName::of_path(&STATIC_FOLDER, &item.path) else {
            continue;
        };
        let holder = item.replaces.as_ref().unwrap_or(&item.parent);
        let Some(at) = all.iter().position(|facts| {
            let mut parts = facts.facts.parts.iter();
            parts.any(|part| part.name == *holder)
        }) else {
            continue;
        };
        let mut part = PartFact::new(
            name.clone(),
            &STATIC_FOLDER,
            file_name(&item.path),
            Place::file(&item.file),
        );
        part.parent = Some(item.parent);
        part.folder = Folder::new(&item.path).ok();
        part.facts = Vec::from_iter(item.served_at.map(|value| Fact {
            name: FactName::ServedAt,
            value,
        }));
        if let Some(old) = item.replaces {
            for facts in all.iter_mut() {
                facts.facts.parts.retain_mut(|other| {
                    if other.name == old {
                        part.parent.clone_from(&other.parent);
                        part.pages.append(&mut other.pages);
                        return false;
                    }
                    if other.parent.as_ref() == Some(&old) {
                        other.parent = Some(name.clone());
                    }
                    true
                });
                rename(
                    &mut facts.facts,
                    &HashMap::from([(old.clone(), name.clone())]),
                );
            }
        }
        all[at].facts.parts.push(part);
    }
    for facts in all.iter_mut() {
        facts.facts.sort();
    }
}

/// The static folders to make, by path.
fn made(all: &[ReaderFacts], files: &[String]) -> Vec<Made> {
    let parts = Parts::new(all);
    let mut served: BTreeMap<&str, Vec<&ServedFact>> = BTreeMap::new();
    for fact in all.iter().flat_map(|facts| &facts.facts.served) {
        served.entry(&fact.to_path).or_default().push(fact);
    }
    let not_owned: HashSet<&str> = all
        .iter()
        .flat_map(|facts| &facts.facts.not_owned)
        .map(String::as_str)
        .collect();
    let mut found: Vec<Made> = Vec::new();
    for (path, facts) in served {
        let start = in_folder(path, "");
        let from = files.partition_point(|file| *file < start);
        let file = files[from..]
            .iter()
            .take_while(|file| file.starts_with(&start))
            .find(|file| !file_name(file).starts_with('.') && !not_owned.contains(file.as_str()));
        // A folder that is not in the repository, or that the map leaves
        // out, and a folder in a static folder.
        let Some(file) = file.filter(|_| path != "." && !is_skipped(&in_folder(path, "x"))) else {
            continue;
        };
        let above = |part: &&PartFact| at_or_above(Parts::folder(part), path);
        if parts
            .folders
            .iter()
            .copied()
            .any(|p| is_static(p) && above(&p))
            || found.iter().any(|other| at_or_above(&other.path, path))
        {
            continue;
        }
        // A folder part of a reader has its path in its name; it has no
        // folder beside a crate or a Go module (D126).
        let same: Vec<&PartFact> = parts
            .by_name
            .values()
            .copied()
            .filter(|part| part.role.is_code())
            .filter(|part| match &part.folder {
                Some(folder) => folder.as_str() == path,
                None => {
                    part.own_files.is_empty()
                        && part.kind.as_str().ends_with("-folder")
                        && part.name.as_str().split_once(':').map(|(_, at)| at) == Some(path)
                }
            })
            .collect();
        // An App or a part with code of its own is the folder already.
        if same
            .iter()
            .any(|part| part.role == Role::App || !part.own_files.is_empty())
        {
            continue;
        }
        let replaces = same.iter().map(|part| &part.name).min().cloned();
        if replaces.is_none() && holds_code(&parts, path) {
            continue;
        }
        let Some((app, at)) = server(&parts, &facts, path) else {
            continue;
        };
        // The folder of a website beside the server, or what the website
        // builds, belongs to the website (19d, step 2).
        if let Some(website) = parts.app_above(path, true) {
            let beside = !at_or_above(Parts::folder(website), Parts::folder(app));
            if beside || BUILT.contains(&file_name(path)) {
                continue;
            }
        }
        found.push(Made {
            path: path.to_owned(),
            parent: app.name.clone(),
            replaces,
            served_at: at,
            file: file.clone(),
        });
    }
    found
}

/// True when a code part is below the folder, but not in a website of its
/// own there.
fn holds_code(parts: &Parts<'_>, path: &str) -> bool {
    let start = in_folder(path, "");
    parts.by_name.values().any(|part| {
        let inside = |file: &str| file.starts_with(&start);
        let is_below = part.role.is_code()
            && (inside(&part.code.path)
                || part.own_files.iter().any(|file| inside(file))
                || part.folder.as_ref().is_some_and(|f| inside(f.as_str())));
        is_below
            && !parts
                .by_name
                .get(parts.top(&part.name))
                .is_some_and(|app| is_website(app) && inside(Parts::folder(app)))
    })
}

/// The App that contains the folder (D715): of the Apps that serve it, the
/// one with the deepest folder above it, else the first by name; and the
/// paths where it serves the folder.
fn server<'a>(
    parts: &Parts<'a>,
    facts: &[&ServedFact],
    path: &str,
) -> Option<(&'a PartFact, Option<String>)> {
    let apps: Vec<(&PartFact, &ServedFact)> = facts
        .iter()
        .filter_map(|fact| {
            let app = parts.top(parts.server(fact)?);
            let app = parts.by_name.get(app)?;
            (app.role == Role::App).then_some((*app, *fact))
        })
        .collect();
    let app = apps.iter().map(|(app, _)| *app).max_by_key(|app| {
        let folder = Parts::folder(app);
        let own = at_or_above(folder, path).then(|| depth(folder));
        (own, std::cmp::Reverse(&app.name))
    })?;
    let at: BTreeSet<&str> = apps
        .iter()
        .filter(|(other, _)| other.name == app.name)
        .filter_map(|(_, fact)| fact.served_at.as_deref())
        .collect();
    let at = (!at.is_empty()).then(|| Vec::from_iter(at).join(", "));
    Some((app, at))
}

#[cfg(test)]
mod tests;
