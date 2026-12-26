//! The compared map without the changes that only a file that cannot be read
//! makes (07c, D1013): a part that one of the two maps lacks because of such
//! a file is not new, and nobody removed it.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use ikarita_model::{EntryPoint, Page, Part, Relation, Role, StableName, Unread};

use crate::build::CoreMap;

/// The files that only `one` of the two maps could not read. A file that both
/// could not read hides the same parts in both, so it makes no change. A
/// template of new projects hides nothing that a person knows.
pub(crate) fn only_unread<'a>(one: &'a [Unread], other: &[Unread]) -> Vec<&'a Unread> {
    let is_new = |file: &&Unread| other.iter().all(|own| own.path != file.path);
    let files = one.iter().filter(|file| !file.template);
    files.filter(is_new).collect()
}

/// The folders of these files, each with its `/`; the root folder is empty.
struct Folders<'a>(Vec<&'a str>);

impl<'a> Folders<'a> {
    fn of(files: &[&'a Unread]) -> Self {
        let folder = |file: &&'a Unread| {
            let end = file.path.rfind('/').map_or(0, |at| at + 1);
            &file.path[..end]
        };
        Folders(files.iter().map(folder).collect())
    }

    fn hold(&self, part: &Part) -> bool {
        self.0.iter().any(|own| part.code.path.starts_with(own))
    }

    /// True for a part that can be missing because of these files: its code is
    /// in one of the folders, or it is outside the code and only the code of
    /// such a folder can name it.
    fn hide(&self, part: &Part) -> bool {
        !self.0.is_empty() && (self.hold(part) || matches!(part.role, Role::Data | Role::Outside))
    }
}

/// The parts of `own` that `other` lacks because of the files in `folders`,
/// with each holder that has only such parts.
fn hidden<'a>(own: &'a CoreMap, other: &CoreMap, folders: &Folders) -> HashSet<&'a StableName> {
    let there: HashSet<&StableName> = other.map.parts.iter().map(|part| &part.name).collect();
    let mut inside: HashMap<&StableName, Vec<&StableName>> = HashMap::new();
    for part in &own.map.parts {
        if let Some(parent) = &part.parent {
            inside.entry(parent).or_default().push(&part.name);
        }
    }
    let missing = own.map.parts.iter();
    let missing: Vec<&Part> = missing.filter(|part| !there.contains(&part.name)).collect();
    let mut found: HashSet<&StableName> = missing
        .iter()
        .filter(|part| folders.hide(part))
        .map(|part| &part.name)
        .collect();
    // A holder goes and comes with the parts in it: a part with no holder
    // breaks the map.
    loop {
        let before = found.len();
        for part in &missing {
            let held = inside.get(&part.name).map_or(&[][..], |list| list);
            if !held.is_empty() && held.iter().all(|name| found.contains(name)) {
                found.insert(&part.name);
            }
        }
        if found.len() == before {
            return found;
        }
    }
}

/// The compared map for the change of `now`: with the parts and the relations
/// that it lacks because of a file that only it could not read, and with none
/// of the ones that `now` lacks because of such a file.
#[must_use]
pub fn comparable<'a>(now: &CoreMap, before: &'a CoreMap) -> Cow<'a, CoreMap> {
    let lost_now = only_unread(&now.unread, &before.unread);
    let lost_before = only_unread(&before.unread, &now.unread);
    if lost_now.is_empty() && lost_before.is_empty() {
        return Cow::Borrowed(before);
    }
    let (at_now, at_before) = (Folders::of(&lost_now), Folders::of(&lost_before));
    let gone = with_no_child_left(before, hidden(before, now, &at_now));
    let mut made = before.clone();
    made.map.parts.retain(|part| !gone.contains(&part.name));
    made.contents.retain(|own| !gone.contains(&own.part));
    let come = hidden(now, before, &at_before);
    let added = now.map.parts.iter();
    let added = added.filter(|part| come.contains(&part.name)).cloned();
    made.map.parts.extend(added);
    let contents = now.contents.iter();
    let contents = contents.filter(|own| come.contains(&own.part)).cloned();
    made.contents.extend(contents);
    add_holders(now, &mut made);
    made.map.parts.sort_by(|a, b| a.name.cmp(&b.name));
    made.contents.sort_by(|a, b| a.part.cmp(&b.part));
    same_items(
        now,
        &mut made,
        !lost_now.is_empty(),
        !lost_before.is_empty(),
    );
    made.map.relations = relations(now, before, &made, &[at_now, at_before]);
    Cow::Owned(made)
}

/// Without each part whose parts stay: they need it.
fn with_no_child_left<'a>(
    own: &'a CoreMap,
    mut gone: HashSet<&'a StableName>,
) -> HashSet<&'a StableName> {
    loop {
        let kept: Vec<&StableName> = own
            .map
            .parts
            .iter()
            .filter(|part| !gone.contains(&part.name))
            .filter_map(|part| part.parent.as_ref())
            .filter(|parent| gone.contains(parent))
            .collect();
        if kept.is_empty() {
            return gone;
        }
        for name in kept {
            gone.remove(name);
        }
    }
}

/// The holders of the added parts that the compared map does not have.
fn add_holders(now: &CoreMap, made: &mut CoreMap) {
    let mut names: HashSet<StableName> = made
        .map
        .parts
        .iter()
        .map(|part| part.name.clone())
        .collect();
    let mut at = 0;
    while let Some(part) = made.map.parts.get(at) {
        at += 1;
        let Some(parent) = part.parent.clone().filter(|name| !names.contains(name)) else {
            continue;
        };
        let holder = now.map.parts.iter().find(|own| own.name == parent);
        made.map.parts.extend(holder.cloned());
        let content = now.contents.iter().find(|own| own.part == parent);
        made.contents.extend(content.cloned());
        names.insert(parent);
    }
}

/// The addresses and the pages that a part of both maps lacks in the map with
/// the file: another part that is hidden can give them. A data store and a
/// service are what the code says about them, and some of this code is hidden.
fn same_items(now: &CoreMap, made: &mut CoreMap, lost_now: bool, lost_before: bool) {
    let own: HashMap<&StableName, &Part> = now
        .map
        .parts
        .iter()
        .map(|part| (&part.name, part))
        .collect();
    for part in &mut made.map.parts {
        let Some(now) = own.get(&part.name) else {
            continue;
        };
        if matches!(part.role, Role::Data | Role::Outside) {
            *part = (*now).clone();
            continue;
        }
        let (sides, address) = ((lost_now, lost_before), |own: &EntryPoint| {
            (own.interface, own.label.clone(), own.pattern.clone())
        });
        same(&mut part.entry_points, &now.entry_points, sides, address);
        let page = |own: &Page| (own.label.clone(), own.pattern.clone());
        same(&mut part.pages, &now.pages, sides, page);
    }
}

/// Takes away what only the compared map has when the map of now lost items,
/// and adds what only now has when the compared map lost some. A place is no
/// part of `key`: a line that moves makes no change.
fn same<T: Clone, K: PartialEq>(
    old: &mut Vec<T>,
    new: &[T],
    (lost_now, lost_before): (bool, bool),
    key: impl Fn(&T) -> K,
) {
    let has = |all: &[T], own: &T| all.iter().any(|other| key(other) == key(own));
    if lost_now {
        old.retain(|own| has(new, own));
    }
    if lost_before {
        let more: Vec<T> = new.iter().filter(|own| !has(old, own)).cloned().collect();
        old.extend(more);
    }
}

/// The relations of the compared map. The ones with an end in a folder of
/// such a file are the ones of now: the other map cannot know them.
fn relations(
    now: &CoreMap,
    before: &CoreMap,
    made: &CoreMap,
    folders: &[Folders; 2],
) -> Vec<Relation> {
    let parts: HashMap<&StableName, &Part> = made
        .map
        .parts
        .iter()
        .map(|part| (&part.name, part))
        .collect();
    let unsure = |own: &&Relation| {
        [&own.from, &own.to].iter().any(|name| {
            let part = parts.get(name);
            part.is_some_and(|part| folders.iter().any(|own| own.hold(part)))
        })
    };
    let known = |own: &&Relation| parts.contains_key(&own.from) && parts.contains_key(&own.to);
    let old = before.map.relations.iter();
    let new = now.map.relations.iter();
    let mut all: Vec<Relation> = old
        .filter(|own| known(own) && !unsure(own))
        .chain(new.filter(|own| known(own) && unsure(own)))
        .cloned()
        .collect();
    all.sort_by(|a, b| (&a.from, &a.to).cmp(&(&b.from, &b.to)));
    all
}
