//! The join of the website that a Worker serves (19d, "The join"; D225):
//! each fact `served-folder` of a reader has two paths, and the core finds
//! the two parts by their folders. The fact is exact, or approximate
//! (`served-folder-above`) when the folder is not in the tree and the
//! website above it contains another website.

use std::collections::{HashMap, HashSet};

use ikarita_model::{FactKind, NotLookedFor, Output, PartFact, Role, ServedFact, StableName};

use crate::calls::Servers;
use crate::merge::Use;
use crate::run::ReaderFacts;

/// The text of the entry of a served folder that no website holds (19d).
pub(crate) const NO_WEBSITE: &str = "folders that a Worker serves and no website of the map holds";

/// The folder of a path: `.` for a path in the root folder.
pub(crate) fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or(".", |(folder, _)| folder)
}

/// True when the folder `upper` is at or above the path `lower`.
fn at_or_above(upper: &str, lower: &str) -> bool {
    upper == lower
        || upper == "."
        || lower
            .strip_prefix(upper)
            .is_some_and(|rest| rest.starts_with('/'))
}

fn depth(folder: &str) -> usize {
    if folder == "." {
        0
    } else {
        folder.split('/').count() + 1
    }
}

fn is_website(part: &PartFact) -> bool {
    part.outputs.contains(&Output::Website)
}

/// The parts of all readers, by name, by folder and by owned file; the
/// join of a job (21c) uses them too.
pub(crate) struct Parts<'a> {
    pub(crate) by_name: HashMap<&'a StableName, &'a PartFact>,
    /// Each code part with a folder.
    folders: Vec<&'a PartFact>,
    pub(crate) owners: HashMap<&'a str, &'a StableName>,
}

impl<'a> Parts<'a> {
    pub(crate) fn new(all: &'a [ReaderFacts]) -> Self {
        let mut parts: Vec<&PartFact> = all.iter().flat_map(|f| &f.facts.parts).collect();
        parts.sort_by(|a, b| a.name.cmp(&b.name));
        let mut owners = HashMap::new();
        for part in &parts {
            for file in &part.own_files {
                owners.entry(file.as_str()).or_insert(&part.name);
            }
        }
        Parts {
            by_name: parts.iter().map(|part| (&part.name, *part)).collect(),
            folders: parts
                .iter()
                .copied()
                .filter(|part| part.role.is_code() && part.folder.is_some())
                .collect(),
            owners,
        }
    }

    fn folder(part: &PartFact) -> &str {
        part.folder.as_ref().map_or(".", |folder| folder.as_str())
    }

    /// The App with the deepest folder at or above the path; in one folder,
    /// a website first when `website` says so, then the first by name.
    pub(crate) fn app_above(&self, path: &str, website: bool) -> Option<&'a PartFact> {
        self.folders
            .iter()
            .copied()
            .filter(|part| part.role == Role::App && at_or_above(Self::folder(part), path))
            .filter(|part| !website || is_website(part))
            .max_by_key(|part| {
                (
                    depth(Self::folder(part)),
                    is_website(part),
                    std::cmp::Reverse(&part.name),
                )
            })
    }

    /// The part of level 1 that contains the part.
    pub(crate) fn top(&self, name: &'a StableName) -> &'a StableName {
        let mut top = name;
        for _ in 0..=self.by_name.len() {
            match self.by_name.get(top).and_then(|part| part.parent.as_ref()) {
                Some(parent) => top = parent,
                None => break,
            }
        }
        top
    }

    /// True when one part contains the other, or both are one part.
    fn related(&self, a: &'a StableName, b: &'a StableName) -> bool {
        let chain = |start: &'a StableName| {
            let mut seen = vec![start];
            let mut next = start;
            for _ in 0..=self.by_name.len() {
                match self.by_name.get(next).and_then(|part| part.parent.as_ref()) {
                    Some(parent) => {
                        seen.push(parent);
                        next = parent;
                    }
                    None => break,
                }
            }
            seen
        };
        chain(a).contains(&b) || chain(b).contains(&a)
    }
}

/// The facts "uses" of the served folders, the entries of the folders
/// that no website holds, and the servers of the websites for the path
/// join (22c). `files` are the files of the tree.
pub(crate) fn served_uses(
    all: &[ReaderFacts],
    files: &[String],
) -> (Vec<Use>, Vec<NotLookedFor>, Servers) {
    let parts = Parts::new(all);
    let listed: HashSet<&str> = files.iter().map(String::as_str).collect();
    let mut tree: HashSet<&str> = HashSet::new();
    for path in files {
        let mut folder = folder_of(path);
        while tree.insert(folder) && folder != "." {
            folder = folder_of(folder);
        }
    }
    let mut uses = Vec::new();
    let mut entries = Vec::new();
    let mut servers = Servers::default();
    for fact in all.iter().flat_map(|facts| &facts.facts.served) {
        let ServedFact {
            from_path,
            to_path,
            place,
            name,
        } = fact;
        let from = if listed.contains(from_path.as_str()) {
            parts.owners.get(from_path.as_str()).copied()
        } else {
            None
        };
        let Some(from) = from.or_else(|| {
            parts
                .app_above(folder_of(from_path), false)
                .map(|p| &p.name)
        }) else {
            continue;
        };
        let in_tree = tree.contains(to_path.as_str());
        let same_folder: Vec<&PartFact> = parts
            .folders
            .iter()
            .copied()
            .filter(|part| Parts::folder(part) == to_path)
            .collect();
        let exact_folder = same_folder
            .iter()
            .copied()
            .max_by_key(|part| (is_website(part), std::cmp::Reverse(&part.name)));
        let (to, kind) = match exact_folder {
            Some(part) => (part, FactKind::ServedFolder),
            None => match parts.app_above(to_path, true) {
                Some(app) => {
                    let inner = parts.folders.iter().any(|other| {
                        other.role == Role::App
                            && is_website(other)
                            && other.name != app.name
                            && Parts::folder(other) != Parts::folder(app)
                            && at_or_above(Parts::folder(app), Parts::folder(other))
                    });
                    let kind = if !in_tree && inner {
                        FactKind::ServedFolderAbove
                    } else {
                        FactKind::ServedFolder
                    };
                    (app, kind)
                }
                None => {
                    let own = parts.top(from);
                    let above = parts.app_above(to_path, false).map(|app| &app.name);
                    if above != Some(own) {
                        entries.push(NotLookedFor {
                            text: NO_WEBSITE.to_owned(),
                            place: Some(place.clone()),
                        });
                    }
                    continue;
                }
            },
        };
        if parts.related(from, &to.name) {
            // A Worker in the same App as its website (22c, case 2).
            servers
                .inner
                .push((from.clone(), parts.top(&to.name).clone()));
            continue;
        }
        servers.serves.push((from.clone(), to.name.clone()));
        uses.push(Use {
            from: from.clone(),
            to: to.name.clone(),
            fact: kind,
            place: place.clone(),
            name: Some(name.clone()),
        });
    }
    (uses, entries, servers)
}

#[cfg(test)]
mod tests;
