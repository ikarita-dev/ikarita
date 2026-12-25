//! Where the website shows a content folder (28a, "Where the content is shown"; D508): the pages and the REST routes that the relations of the map reach from the parts that read the folder.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use ikarita_model::{Fact, FactKind, FactName, Interface, Map, Part, Role, StableName};

/// The most steps of the walk from a part that reads the folder.
const STEPS: usize = 6;
/// The most items of the fact.
const ITEMS: usize = 5;

/// True for a relation between two code parts that carries the content
/// (rule 1).
const fn is_followed(fact: FactKind) -> bool {
    matches!(
        fact,
        FactKind::Import
            | FactKind::UseLine
            | FactKind::Path
            | FactKind::GoImport
            | FactKind::Constant
            | FactKind::ClassName
            | FactKind::Calls
            | FactKind::CallsRoute
            | FactKind::CallsAction
    )
}

/// The labels of the pages and routes of one part (rule 3).
fn labels(part: &Part) -> impl Iterator<Item = &str> {
    let pages = part.pages.iter().map(|page| page.label.as_str());
    let routes = part
        .entry_points
        .iter()
        .filter(|entry| entry.interface == Interface::Rest);
    pages
        .filter(|label| label.starts_with('/'))
        .chain(routes.map(|entry| entry.label.as_str()))
}

struct Walk<'a> {
    parts: HashMap<&'a StableName, &'a Part>,
    /// The parts that use each part.
    users: HashMap<&'a StableName, Vec<&'a StableName>>,
    /// The parts that import each App itself (rule 2). A call of a path that
    /// no route of the App has says nothing about the content.
    importers: HashMap<&'a StableName, Vec<&'a StableName>>,
}

impl<'a> Walk<'a> {
    fn new(map: &'a Map) -> Self {
        let parts: HashMap<&StableName, &Part> =
            map.parts.iter().map(|part| (&part.name, part)).collect();
        let mut users: HashMap<&StableName, Vec<&StableName>> = HashMap::new();
        let mut importers: HashMap<&StableName, Vec<&StableName>> = HashMap::new();
        for relation in &map.relations {
            let mut facts = relation.found.iter().map(|found| found.fact);
            if !facts.clone().any(is_followed) {
                continue;
            }
            users.entry(&relation.to).or_default().push(&relation.from);
            if parts
                .get(&relation.to)
                .is_some_and(|to| to.role == Role::App)
                && facts.any(|fact| is_followed(fact) && !fact.is_call())
            {
                importers
                    .entry(&relation.to)
                    .or_default()
                    .push(&relation.from);
            }
        }
        Walk {
            parts,
            users,
            importers,
        }
    }

    /// The Apps that contain a part.
    fn apps(&self, name: &'a StableName) -> Vec<&'a StableName> {
        let mut apps = Vec::new();
        let mut next = self.parts.get(name).and_then(|part| part.parent.as_ref());
        while let Some(up) = next {
            let Some(part) = self.parts.get(up) else {
                break;
            };
            if part.role == Role::App {
                apps.push(up);
            }
            next = part.parent.as_ref();
        }
        apps
    }

    /// The value of the fact, or `None` when the walk reaches no page.
    fn value(&self, readers: &[&'a StableName]) -> Option<String> {
        let mut seen: HashSet<&StableName> = readers.iter().copied().collect();
        let mut queue: VecDeque<(&StableName, usize)> =
            readers.iter().map(|name| (*name, 0)).collect();
        // Each label with its lowest number of steps.
        let mut found: BTreeMap<&str, usize> = BTreeMap::new();
        while let Some((name, steps)) = queue.pop_front() {
            let Some(part) = self.parts.get(name) else {
                continue;
            };
            let mut shows = false;
            for label in labels(part) {
                found.entry(label).or_insert(steps);
                shows = true;
            }
            if shows || steps == STEPS {
                continue;
            }
            let apps = self.apps(name);
            let users = self.users.get(name).into_iter();
            let importers = apps.iter().filter_map(|app| self.importers.get(app));
            for user in users.chain(importers).flatten() {
                if seen.insert(user) {
                    queue.push_back((user, steps + 1));
                }
            }
        }
        // The nearest first, then the byte order of the label: the map is in
        // that order, and the sort is stable.
        let mut list: Vec<(&str, usize)> = found.into_iter().collect();
        list.sort_by_key(|(_, steps)| *steps);
        let more = list.len().saturating_sub(ITEMS);
        let mut words: Vec<String> = list
            .into_iter()
            .take(ITEMS)
            .map(|(label, _)| label.to_owned())
            .collect();
        if more > 0 {
            words.push(format!("+{more} more"));
        }
        (!words.is_empty()).then(|| words.join(", "))
    }
}

/// Adds the fact `shown-at` to each content folder of the map: each folder
/// part that is a data part.
pub(crate) fn add_shown_at(map: &mut Map) {
    let is_content = |part: &Part| part.role == Role::Data && part.is_folder_part();
    if !map.parts.iter().any(is_content) {
        return;
    }
    let values: Vec<(usize, String)> = {
        let walk = Walk::new(map);
        let mut readers: HashMap<&StableName, Vec<&StableName>> = HashMap::new();
        for relation in &map.relations {
            readers
                .entry(&relation.to)
                .or_default()
                .push(&relation.from);
        }
        map.parts
            .iter()
            .enumerate()
            .filter(|(_, part)| is_content(part))
            .filter_map(|(at, part)| Some((at, walk.value(readers.get(&part.name)?)?)))
            .collect()
    };
    for (at, value) in values {
        map.parts[at].facts.push(Fact {
            name: FactName::ShownAt,
            value,
        });
    }
}

#[cfg(test)]
mod tests;
