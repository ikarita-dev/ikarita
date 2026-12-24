//! The join of the Apps that only build the code of an App of another
//! reader (27a, "One box for a Rails app"; D423): the JavaScript of a
//! Rails app sits inside the Rails app. Each App of `joins` goes into the
//! App of `hosts` of a different reader with the deepest folder at or
//! above its folder. Its box goes away: a folder of it with the folder of
//! a part of the host becomes that part, and each other part moves under
//! the part that took its parent. Its files, tags, entry points, pages
//! and facts go to the host, and each fact that names a removed part names
//! the part that took it. A folder that stays takes the word that the
//! host gives that folder (D431). An App with no host stays as it is.
//! An App of `inside` becomes a part of the host with its folder (D440).

use std::collections::{HashMap, HashSet};

use ikarita_model::{Facts, LeftOutReason, PartFact, StableName, UsesTarget};

use crate::run::ReaderFacts;

/// True when the folder `upper` is at or above the folder `lower`.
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
        folder.split('/').count()
    }
}

fn folder(part: &PartFact) -> Option<&str> {
    part.folder.as_ref().map(|folder| folder.as_str())
}

/// One App that joins its host: the index of its reader and its name, and
/// the index of the reader of the host and the name of the host.
struct Pair {
    reader: usize,
    app: StableName,
    host_reader: usize,
    host: StableName,
}

/// Puts the parts of each App of `joins` inside its host.
pub(crate) fn join_hosted(all: &mut [ReaderFacts]) {
    for pair in pairs(all) {
        let renamed = move_parts(all, &pair);
        for facts in all.iter_mut() {
            // Its packages go to the host App, not to a folder (D423): the
            // pins of an import map too (27e, D420).
            for fact in &mut facts.facts.packages {
                if fact.from == pair.app {
                    fact.from = pair.host.clone();
                }
            }
            rename(&mut facts.facts, &renamed);
        }
    }
    nest_inside(all);
    for facts in all.iter_mut() {
        facts.facts.sort();
    }
}

/// The counts of the files that a part left out, by reason.
type LeftOut = Vec<(LeftOutReason, u32)>;

/// Makes each App of `inside` a part of the App of `hosts` of another
/// reader with the same folder (D440): a program in the folder of a Rails
/// app is a part of the Rails app, with its own parts.
fn nest_inside(all: &mut [ReaderFacts]) {
    let mut hosts: Vec<(usize, StableName, String)> = Vec::new();
    for (at, facts) in all.iter().enumerate() {
        for name in &facts.facts.hosts {
            let part = facts.facts.parts.iter().find(|part| &part.name == name);
            if let Some(found) = part.and_then(folder) {
                hosts.push((at, name.clone(), found.to_owned()));
            }
        }
    }
    // The files that each moved App left out count for its host (02a: only
    // an App has them).
    let mut left: Vec<(usize, StableName, LeftOut)> = Vec::new();
    for (at, facts) in all.iter_mut().enumerate() {
        let inside = std::mem::take(&mut facts.facts.inside);
        for part in facts.facts.parts.iter_mut() {
            if part.parent.is_some() || !inside.contains(&part.name) {
                continue;
            }
            let own = folder(part).unwrap_or_default().to_owned();
            if let Some((reader, host, _)) = hosts
                .iter()
                .find(|(reader, _, found)| *reader != at && *found == own)
            {
                part.parent = Some(host.clone());
                // A part inside an App has the role `inside` (02a); it keeps
                // its kind and its word.
                part.role = ikarita_model::Role::Inside;
                left.push((*reader, host.clone(), std::mem::take(&mut part.left_out)));
            }
        }
    }
    for (reader, host, counts) in left {
        if let Some(into) = all[reader].facts.parts.iter_mut().find(|p| p.name == host) {
            for (reason, count) in counts {
                match into.left_out.iter_mut().find(|(own, _)| *own == reason) {
                    Some((_, total)) => *total += count,
                    None => into.left_out.push((reason, count)),
                }
            }
            into.left_out.sort();
        }
    }
}

/// The App of each joining App, in the order of the readers and names.
fn pairs(all: &[ReaderFacts]) -> Vec<Pair> {
    let joining: HashSet<&StableName> = all.iter().flat_map(|f| &f.facts.joins).collect();
    let mut hosts: Vec<(usize, &StableName, &str)> = Vec::new();
    for (at, facts) in all.iter().enumerate() {
        for name in facts
            .facts
            .hosts
            .iter()
            .filter(|name| !joining.contains(name))
        {
            let part = facts.facts.parts.iter().find(|part| &part.name == name);
            if let Some(found) = part.and_then(folder) {
                hosts.push((at, name, found));
            }
        }
    }
    let mut pairs = Vec::new();
    for (at, facts) in all.iter().enumerate() {
        for app in &facts.facts.joins {
            let part = facts.facts.parts.iter().find(|part| &part.name == app);
            let Some(own) = part.and_then(folder) else {
                continue;
            };
            let host = hosts
                .iter()
                .filter(|(reader, _, found)| *reader != at && at_or_above(found, own))
                .max_by_key(|(_, name, found)| (depth(found), std::cmp::Reverse(*name)));
            if let Some((host_reader, host, _)) = host {
                pairs.push(Pair {
                    reader: at,
                    app: app.clone(),
                    host_reader: *host_reader,
                    host: (*host).clone(),
                });
            }
        }
    }
    pairs
}

/// The top part of a part among the parts of one reader.
fn top<'a>(
    parents: &HashMap<&'a StableName, Option<&'a StableName>>,
    name: &'a StableName,
) -> &'a StableName {
    let mut top = name;
    for _ in 0..=parents.len() {
        match parents.get(top).copied().flatten() {
            Some(parent) => top = parent,
            None => break,
        }
    }
    top
}

/// The parts of one reader whose top part is `app`.
fn tree_of(facts: &Facts, app: &StableName) -> HashSet<StableName> {
    let parents: HashMap<&StableName, Option<&StableName>> = facts
        .parts
        .iter()
        .map(|part| (&part.name, part.parent.as_ref()))
        .collect();
    facts
        .parts
        .iter()
        .filter(|part| top(&parents, &part.name) == app)
        .map(|part| part.name.clone())
        .collect()
}

/// Moves the parts of one joining App into its host; the removed parts
/// with the parts that took them.
fn move_parts(all: &mut [ReaderFacts], pair: &Pair) -> HashMap<StableName, StableName> {
    let host_tree = tree_of(&all[pair.host_reader].facts, &pair.host);
    // The folder of each part of the host with a folder.
    let host_folders: Vec<(String, StableName)> = all[pair.host_reader]
        .facts
        .parts
        .iter()
        .filter(|part| host_tree.contains(&part.name))
        .filter_map(|part| folder(part).map(|found| (found.to_owned(), part.name.clone())))
        .collect();
    let deepest = |path: &str| -> StableName {
        host_folders
            .iter()
            .filter(|(found, _)| at_or_above(found, path))
            .max_by_key(|(found, _)| depth(found))
            .map_or_else(|| pair.host.clone(), |(_, name)| name.clone())
    };
    let same = |path: &str| {
        host_folders
            .iter()
            .find(|(found, _)| found == path)
            .map(|(_, name)| name.clone())
    };
    let words = all[pair.host_reader].facts.folder_words.clone();
    let facts = &mut all[pair.reader].facts;
    let tree = tree_of(facts, &pair.app);
    let mut renamed: HashMap<StableName, StableName> = HashMap::new();
    for part in facts.parts.iter().filter(|part| tree.contains(&part.name)) {
        if part.name == pair.app {
            renamed.insert(part.name.clone(), deepest(folder(part).unwrap_or(".")));
        } else if let Some(found) = folder(part).and_then(same) {
            renamed.insert(part.name.clone(), found);
        }
    }
    let mut removed: Vec<PartFact> = Vec::new();
    let mut kept = Vec::with_capacity(facts.parts.len());
    for mut part in std::mem::take(&mut facts.parts) {
        if renamed.contains_key(&part.name) {
            removed.push(part);
            continue;
        }
        if let Some(parent) = part.parent.as_ref().and_then(|parent| renamed.get(parent)) {
            part.parent = Some(parent.clone());
        }
        // A known folder of the host has its word, whatever reader gives
        // the folder (D431).
        if tree.contains(&part.name)
            && let Some(own) = folder(&part).map(str::to_owned)
            && let Some(known) = words.iter().find(|known| known.folder == own)
        {
            known.word.clone_into(&mut part.word);
        }
        kept.push(part);
    }
    facts.parts = kept;
    facts.joins.retain(|app| app != &pair.app);
    let host_parts = &mut all[pair.host_reader].facts.parts;
    for part in removed {
        // What the App holds goes to the host App, not to a folder of it.
        let target = if part.name == pair.app {
            &pair.host
        } else {
            &renamed[&part.name]
        };
        if let Some(into) = host_parts.iter_mut().find(|p| &p.name == target) {
            take(into, part);
        }
    }
    renamed
}

/// Adds what a removed part holds to the part that took it.
fn take(into: &mut PartFact, part: PartFact) {
    into.own_files.extend(part.own_files);
    into.tags.extend(part.tags);
    into.entry_points.extend(part.entry_points);
    into.pages.extend(part.pages);
    into.facts.extend(part.facts);
    for (reason, count) in part.left_out {
        match into.left_out.iter_mut().find(|(own, _)| *own == reason) {
            Some((_, total)) => *total += count,
            None => into.left_out.push((reason, count)),
        }
    }
    into.left_out.sort();
    into.sort();
}

/// Names the part that took each removed part in each fact.
pub(crate) fn rename(facts: &mut Facts, renamed: &HashMap<StableName, StableName>) {
    let swap = |name: &mut StableName| {
        if let Some(to) = renamed.get(name) {
            *name = to.clone();
        }
    };
    for fact in &mut facts.uses {
        swap(&mut fact.from);
        if let UsesTarget::Part(to) = &mut fact.target {
            swap(to);
        }
    }
    facts
        .packages
        .iter_mut()
        .for_each(|fact| swap(&mut fact.from));
    facts
        .variables
        .iter_mut()
        .for_each(|fact| swap(&mut fact.from));
    facts
        .addresses
        .iter_mut()
        .for_each(|fact| swap(&mut fact.from));
    facts
        .path_calls
        .iter_mut()
        .for_each(|fact| swap(&mut fact.from));
    facts.reads.iter_mut().for_each(|fact| swap(&mut fact.from));
    facts.shown.iter_mut().for_each(|fact| swap(&mut fact.from));
    facts.runs.iter_mut().for_each(|fact| swap(&mut fact.job));
}

#[cfg(test)]
mod tests;
