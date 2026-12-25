//! The change of each part (07c, "The change of a part", "The change of
//! an entry point and of a page", "Description not updated"; D34, D44,
//! D53, D139).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use ikarita_model::{Description, Part, StableName};

use super::{ItemChange, NewOrRemoved, PartChange, PartChangeKind};
use crate::build::CoreMap;
use crate::content::PartContent;
use crate::levels::Index;

/// The change of each part of now or of before that has one, by part, and
/// the `Part` of before of each removed part, by name.
pub(crate) fn part_changes(now: &CoreMap, before: &CoreMap) -> (Vec<PartChange>, Vec<Part>) {
    let now_index = Index::new(&now.map);
    let before_index = Index::new(&before.map);
    let now_contents = contents(&now.contents);
    let before_contents = contents(&before.contents);
    let mut changes: BTreeMap<&StableName, PartChange> = BTreeMap::new();
    // The parts whose own change marks the parts that contain them: by
    // number in now, and by number in before.
    let mut marked_now: Vec<usize> = Vec::new();
    let mut marked_before: Vec<usize> = Vec::new();
    for (at, part) in now.map.parts.iter().enumerate() {
        let Some(old_at) = before_index.find(&part.name) else {
            marked_now.push(at);
            changes.insert(&part.name, PartChange::of(part, Some(PartChangeKind::New)));
            continue;
        };
        let old = before_index.part(old_at);
        let same_content = now_contents.get(&part.name) == before_contents.get(&part.name);
        if same_content && same_fields(old, part) {
            continue;
        }
        marked_now.push(at);
        marked_before.push(old_at);
        let mut item = PartChange::of(part, Some(PartChangeKind::Changed));
        item.description_not_updated = description_not_updated(old, part);
        item.entry_points = item_changes(&old.entry_points, &part.entry_points, |point| {
            (point.interface, point.label.clone(), point.pattern.clone())
        });
        item.pages = item_changes(&old.pages, &part.pages, |page| {
            (page.label.clone(), page.pattern.clone())
        });
        if part.is_folder_part() {
            item.files = changed_files(
                before_contents.get(&part.name).copied(),
                now_contents.get(&part.name).copied(),
            );
        }
        changes.insert(&part.name, item);
    }
    let mut removed_parts = Vec::new();
    for (at, part) in before.map.parts.iter().enumerate() {
        if now_index.find(&part.name).is_none() {
            marked_before.push(at);
            removed_parts.push(part.clone());
            changes.insert(
                &part.name,
                PartChange::of(part, Some(PartChangeKind::Removed)),
            );
        }
    }
    // changedInside: each part of now that contains, in now or in before,
    // a part with a change, and that is not new.
    let mut inside: HashSet<&StableName> = HashSet::new();
    for at in marked_now {
        let chain = &now_index.chains[at];
        inside.extend(
            chain[..chain.len().saturating_sub(1)]
                .iter()
                .map(|&up| now_index.name(up)),
        );
    }
    for at in marked_before {
        let chain = &before_index.chains[at];
        inside.extend(
            chain[..chain.len().saturating_sub(1)]
                .iter()
                .map(|&up| before_index.name(up))
                .filter(|name| now_index.find(name).is_some()),
        );
    }
    // A new part never has the flag: the mark "new" covers the parts
    // inside it, as "removed" does for a removed part (07c).
    for name in inside {
        let item = changes
            .entry(name)
            .or_insert_with(|| PartChange::of_name(name, None));
        item.changed_inside = item.change != Some(PartChangeKind::New);
    }
    (changes.into_values().collect(), removed_parts)
}

impl PartChange {
    fn of(part: &Part, change: Option<PartChangeKind>) -> Self {
        Self::of_name(&part.name, change)
    }

    fn of_name(part: &StableName, change: Option<PartChangeKind>) -> Self {
        PartChange {
            part: part.clone(),
            change,
            changed_inside: false,
            description_not_updated: false,
            entry_points: Vec::new(),
            pages: Vec::new(),
            files: Vec::new(),
        }
    }
}

/// The content of each part by name.
fn contents(list: &[PartContent]) -> HashMap<&StableName, &PartContent> {
    list.iter()
        .map(|content| (&content.part, content))
        .collect()
}

/// The paths of the files that only one of the two contents has, or that
/// have another hash, in byte order.
fn changed_files(old: Option<&PartContent>, new: Option<&PartContent>) -> Vec<String> {
    let files = |content: Option<&PartContent>| -> BTreeSet<(String, String)> {
        content
            .iter()
            .flat_map(|content| &content.files)
            .map(|file| (file.path.clone(), file.sha256.clone()))
            .collect()
    };
    let (old, new) = (files(old), files(new));
    let paths: BTreeSet<&String> = old
        .symmetric_difference(&new)
        .map(|(path, _)| path)
        .collect();
    paths.into_iter().cloned().collect()
}

/// The texts of a description that 07c compares.
fn texts(description: Option<&Description>) -> (Option<&str>, Option<&str>) {
    description.map_or((None, None), |description| {
        (
            description
                .doc_comment
                .as_ref()
                .map(|text| text.text.as_str()),
            description
                .manifest_description
                .as_ref()
                .map(|text| text.text.as_str()),
        )
    })
}

/// True when the own fields of a part are the same (07c, rule 2): no
/// place and no line number is compared.
fn same_fields(old: &Part, new: &Part) -> bool {
    old.parent == new.parent
        && old.label == new.label
        && old.outputs == new.outputs
        && old.tags == new.tags
        && facts(old) == facts(new)
        && texts(old.description.as_ref()) == texts(new.description.as_ref())
        && points(old) == points(new)
        && pages(old) == pages(new)
}

/// The facts of a part: the file that sets the engine of a data store has no
/// line here.
fn facts(part: &Part) -> Vec<(ikarita_model::FactName, String)> {
    let value = |fact: &ikarita_model::Fact| fact.chooser().map(|place| place.path);
    let facts = part.facts.iter();
    facts
        .map(|fact| (fact.name, value(fact).unwrap_or_else(|| fact.value.clone())))
        .collect()
}

/// The entry points of a part with no place, sorted.
fn points(part: &Part) -> Vec<(ikarita_model::Interface, &str, &str)> {
    let mut list: Vec<_> = part
        .entry_points
        .iter()
        .map(|point| {
            (
                point.interface,
                point.label.as_str(),
                point.pattern.as_str(),
            )
        })
        .collect();
    list.sort_unstable();
    list
}

/// The pages of a part with no place, sorted.
fn pages(part: &Part) -> Vec<(&str, &str)> {
    let mut list: Vec<_> = part
        .pages
        .iter()
        .map(|page| (page.label.as_str(), page.pattern.as_str()))
        .collect();
    list.sort_unstable();
    list
}

/// "Description not updated" of a changed part (07c, D53): its
/// description is not null in both maps, and each of its texts is the
/// same. For a part with an entry, the hash of the entry says it (29a):
/// the code changed after the text.
fn description_not_updated(old: &Part, new: &Part) -> bool {
    let entry = new
        .description
        .as_ref()
        .and_then(|description| description.description_file.as_ref());
    if let Some(entry) = entry {
        return entry.code_changed;
    }
    old.description.is_some()
        && new.description.is_some()
        && texts(old.description.as_ref()) == texts(new.description.as_ref())
}

/// The items of now that are not in before (new, with the fields of now)
/// and the items of before that are not in now (removed, with the fields
/// of before), by `key`, which leaves out the place. Each item is matched
/// at most once, so two equal items of now and one of before give one new
/// item. The result is in the order of the model (the order of `T`).
fn item_changes<T, K>(old: &[T], new: &[T], key: impl Fn(&T) -> K) -> Vec<ItemChange<T>>
where
    T: Clone + Ord,
    K: Eq + std::hash::Hash,
{
    let count = |list: &[T]| {
        let mut counts: HashMap<K, usize> = HashMap::new();
        for item in list {
            *counts.entry(key(item)).or_default() += 1;
        }
        counts
    };
    let mut old_left = count(old);
    let mut new_left = count(new);
    let mut changes = Vec::new();
    for item in new {
        match old_left.get_mut(&key(item)) {
            Some(left) if *left > 0 => *left -= 1,
            _ => changes.push(ItemChange {
                item: item.clone(),
                change: NewOrRemoved::New,
            }),
        }
    }
    for item in old {
        match new_left.get_mut(&key(item)) {
            Some(left) if *left > 0 => *left -= 1,
            _ => changes.push(ItemChange {
                item: item.clone(),
                change: NewOrRemoved::Removed,
            }),
        }
    }
    changes.sort_by(|a, b| a.item.cmp(&b.item).then(a.change.cmp(&b.change)));
    changes
}
