//! The content folders and the static folders (28a, 28b): one part for each folder that the code reads, the line of each read, the files and facts of the folder parts, and the folders with nothing in them, which are no part.
//!
//! A reader gives only the path that the code reads (`ReadFact`, D541):
//! whether a folder holds code depends on the parts of all readers.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use ikarita_model::{
    CONTENT_FOLDER, FOLDER_NOT_FIXED, Fact, FactKind, FactName, Folder, NotLookedFor, Page, Part,
    PartFact, Place, STATIC_FOLDER, StableName, is_template,
};

use crate::merge::Use;
use crate::run::ReaderFacts;
use crate::served::folder_of;

/// The most groups of the fact `files`, and the most names of `folders`.
const GROUPS: usize = 3;
const NAMES: usize = 5;

pub(crate) fn is_content(part: &PartFact) -> bool {
    part.kind.as_str() == CONTENT_FOLDER.value
}

pub(crate) fn is_static(part: &PartFact) -> bool {
    part.kind.as_str() == STATIC_FOLDER.value
}

fn folder(part: &PartFact) -> &str {
    part.folder.as_ref().map_or(".", |folder| folder.as_str())
}

/// The path and each folder above it, up to the root `.`.
fn upward(path: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(path), |path| (*path != ".").then(|| folder_of(path)))
}

/// Makes one static folder of two readers one part (28a, "The parts"): a
/// website in the folder of a Rails app gives the same `public` as the
/// Rails app. The App of level 1 keeps it, else the first reader. Then each
/// page of a file in a static folder goes to the folder, from the App or
/// the folder above it (D506).
pub(crate) fn join_static(all: &mut [ReaderFacts]) {
    let tops: HashSet<StableName> = all
        .iter()
        .flat_map(|facts| &facts.facts.parts)
        .filter(|part| part.parent.is_none())
        .map(|part| part.name.clone())
        .collect();
    // The reader that keeps each static folder, by its path.
    let mut kept: HashMap<String, (usize, bool)> = HashMap::new();
    for (at, facts) in all.iter().enumerate() {
        for part in facts.facts.parts.iter().filter(|part| is_static(part)) {
            let top = part.parent.as_ref().is_some_and(|up| tops.contains(up));
            let item = kept.entry(folder(part).to_owned()).or_insert((at, top));
            if top && !item.1 {
                *item = (at, top);
            }
        }
    }
    if kept.is_empty() {
        return;
    }
    let mut pages: Vec<(String, Page)> = Vec::new();
    for (at, facts) in all.iter_mut().enumerate() {
        facts.facts.parts.retain_mut(|part| {
            let gone = is_static(part) && kept[folder(part)].0 != at;
            let Some(own) = part.folder.clone() else {
                return true;
            };
            for page in std::mem::take(&mut part.pages) {
                let holder = upward(&page.place.path)
                    .find(|up| kept.contains_key(*up))
                    .filter(|up| gone || !upward(own.as_str()).any(|own| own == *up));
                match holder.map(str::to_owned) {
                    Some(holder) => pages.push((holder, page)),
                    None => part.pages.push(page),
                }
            }
            !gone
        });
    }
    for (holder, page) in pages {
        let parts = &mut all[kept[&holder].0].facts.parts;
        let part = parts
            .iter_mut()
            .find(|part| is_static(part) && folder(part) == holder);
        if let Some(part) = part {
            part.pages.push(page);
            part.sort();
        }
    }
}

/// What the reads of the code give: the content folders, the lines to them
/// and to the static folders, and the entries of the paths that are not a
/// fixed text.
pub(crate) struct Reads {
    pub parts: Vec<PartFact>,
    pub uses: Vec<Use>,
    pub entries: Vec<NotLookedFor>,
}

/// Finds the folder of each path that the code reads (28a, "From the path
/// to the folder").
pub(crate) fn reads(all: &[ReaderFacts], files: &[String]) -> Reads {
    let mut found = Reads {
        parts: Vec::new(),
        uses: Vec::new(),
        entries: Vec::new(),
    };
    if all.iter().all(|facts| facts.facts.reads.is_empty()) {
        return found;
    }
    // Each folder that holds a file of the tree, and each folder that holds
    // a code part, or a page of one, at any depth.
    let listed: HashSet<&str> = files.iter().map(String::as_str).collect();
    let mut tree: HashSet<&str> = HashSet::new();
    for path in files {
        add_upward(&mut tree, folder_of(path));
    }
    let mut code: HashSet<&str> = HashSet::from(["."]);
    let mut statics: HashMap<&str, &PartFact> = HashMap::new();
    for part in all.iter().flat_map(|facts| &facts.facts.parts) {
        if !part.role.is_code() {
            continue;
        }
        if is_static(part) {
            statics.insert(folder(part), part);
        }
        if let Some(folder) = &part.folder {
            add_upward(&mut code, folder.as_str());
        }
        for path in part.own_files.iter().chain([&part.code.path]) {
            add_upward(&mut code, folder_of(path));
        }
        // A template that a part shows is a page of the map, no content
        // (31f, D658).
        for page in &part.pages {
            add_upward(&mut code, folder_of(&page.place.path));
        }
    }
    let mut folders: BTreeSet<&str> = BTreeSet::new();
    for fact in all.iter().flat_map(|facts| &facts.facts.reads) {
        let path = fact.path.as_str();
        let to = if let Some(part) = upward(path).find_map(|up| statics.get(up)) {
            Some((part.name.clone(), part.label.clone()))
        } else {
            let start = if tree.contains(path) {
                Some(path)
            } else {
                listed.contains(path).then(|| folder_of(path))
            };
            start
                .and_then(|start| upward(start).take_while(|up| !code.contains(up)).last())
                .and_then(|folder| {
                    let name = StableName::of_path(&CONTENT_FOLDER, folder).ok()?;
                    folders.insert(folder);
                    Some((name, folder.to_owned()))
                })
        };
        match to {
            Some((to, label)) => found.uses.push(Use {
                from: fact.from.clone(),
                to,
                fact: FactKind::ReadsFolder,
                place: fact.place.clone(),
                name: Some(label),
            }),
            // The start is a folder of code: the folder can be below it.
            None if fact.open && tree.contains(path) => found.entries.push(NotLookedFor {
                text: FOLDER_NOT_FIXED.to_owned(),
                place: Some(fact.place.clone()),
            }),
            None => {}
        }
    }
    found.parts = folders.into_iter().filter_map(content_folder).collect();
    found
}

fn add_upward<'a>(set: &mut HashSet<&'a str>, folder: &'a str) {
    let mut next = folder;
    while set.insert(next) && next != "." {
        next = folder_of(next);
    }
}

fn content_folder(path: &str) -> Option<PartFact> {
    let name = StableName::of_path(&CONTENT_FOLDER, path).ok()?;
    let mut part = PartFact::new(name, &CONTENT_FOLDER, path, Place::file(path));
    part.folder = Folder::new(path).ok();
    Some(part)
}

/// The folder parts with nothing in them (28a, "The parts"): no file that
/// counts, and no part inside.
pub(crate) fn empty(
    parts: &[&PartFact],
    owned: &BTreeMap<StableName, Vec<String>>,
) -> HashSet<StableName> {
    let parents: HashSet<&StableName> = parts
        .iter()
        .filter_map(|part| part.parent.as_ref())
        .collect();
    parts
        .iter()
        .filter(|part| is_content(part) || is_static(part))
        .filter(|part| owned.get(&part.name).is_none_or(Vec::is_empty))
        .map(|part| &part.name)
        .filter(|name| !parents.contains(name))
        .cloned()
        .collect()
}

/// The templates of an engine that no read of the code reaches: a content
/// folder above them does not count them (28a, D717).
pub(crate) fn unread_templates<'a>(all: &[ReaderFacts], files: &'a [String]) -> HashSet<&'a str> {
    let read: HashSet<&str> = all
        .iter()
        .flat_map(|facts| &facts.facts.reads)
        .map(|fact| fact.path.as_str())
        .collect();
    if read.is_empty() {
        return HashSet::new();
    }
    files
        .iter()
        .map(String::as_str)
        .filter(|file| is_template(file) && !upward(file).any(|up| read.contains(up)))
        .collect()
}

/// Gives a folder part its facts and its first file (28a, "The facts of a
/// folder"), from the files that it owns, without the `templates` that no
/// code reads as content.
pub(crate) fn describe(part: &mut Part, fact: &PartFact, templates: &HashSet<&str>) {
    if !is_content(fact) && !is_static(fact) {
        return;
    }
    let path = folder(fact);
    let files: Vec<&str> = part
        .files
        .iter()
        .map(String::as_str)
        .filter(|file| !is_content(fact) || !templates.contains(file))
        .collect();
    part.facts.push(Fact {
        name: FactName::Files,
        value: files_value(&files),
    });
    let below = |file: &str| -> Option<String> {
        let rest = file.strip_prefix(path)?.strip_prefix('/')?;
        rest.split_once('/').map(|(name, _)| name.to_owned())
    };
    let names: BTreeSet<String> = files.iter().filter_map(|file| below(file)).collect();
    if !names.is_empty() {
        let more = names.len() > NAMES;
        let mut list: Vec<String> = names.into_iter().take(NAMES).collect();
        list.extend(more.then(|| "…".to_owned()));
        part.facts.push(Fact {
            name: FactName::Folders,
            value: list.join(", "),
        });
    }
    let first = files
        .iter()
        .find(|file| below(file).is_none())
        .or(files.first());
    if let Some(first) = first {
        part.code = Place::file(first);
    }
}

/// `92 .mdx, 15 .md, 3 other`: the most frequent extension first, at most
/// three; `0` for a folder that holds only code parts (D544).
fn files_value(files: &[&str]) -> String {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for file in files {
        let name = file.rsplit('/').next().unwrap_or(file);
        let end = name.rfind('.').filter(|at| *at > 0 && at + 1 < name.len());
        *counts
            .entry(end.map_or(name, |at| &name[at..]))
            .or_default() += 1;
    }
    if counts.is_empty() {
        return "0".to_owned();
    }
    let mut groups: Vec<(&str, usize)> = counts.into_iter().collect();
    // A stable sort: equal numbers stay in byte order.
    groups.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    let other: usize = groups.iter().skip(GROUPS).map(|(_, count)| count).sum();
    let mut words: Vec<String> = groups
        .iter()
        .take(GROUPS)
        .map(|(end, count)| format!("{count} {end}"))
        .collect();
    if other > 0 {
        words.push(format!("{other} other"));
    }
    words.join(", ")
}

mod served;

pub(crate) use served::add_served;

#[cfg(test)]
mod change_tests;
#[cfg(test)]
mod tests;
