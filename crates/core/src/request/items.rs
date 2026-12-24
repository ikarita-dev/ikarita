//! The frames and the boxes of the picture of an App (33a, "Which folders
//! are open"): the folder of each station is open, and each part stays in
//! its folder.

use std::collections::{BTreeSet, HashSet};

use ikarita_model::{FactName, Part, Role, StableName, Station, TEMPLATE_FOLDER};

use super::numbers::{count, line_of};
use super::{Item, Look, Row};
use crate::levels::Index;

/// The parts that the builder reads: the map of now, and the parts of the
/// compared map that now has no longer.
pub(super) struct Builder<'a, 'm> {
    pub now: &'a Index<'m>,
    pub before: Option<&'a Index<'m>>,
    /// The parts that call an outside service.
    pub callers: HashSet<&'a StableName>,
}

/// True for a part of a folder: the key of its name is not its file.
pub(super) fn is_folder(part: &Part) -> bool {
    part.role == Role::Inside && part.span.is_none() && part.name.key() != part.code.path
}

/// The name of a part in its frame: the last piece of its path, or the path
/// from the folder of the frame, as the tree shows a chain of folders.
fn name_of(part: &Part) -> String {
    let end = if is_folder(part) { "/" } else { "" };
    format!("{}{end}", part.label)
}

/// The order of the tree: the folders, then the files, by the bytes of the
/// name.
fn in_tree_order(items: &mut [Item]) {
    items.sort_by(|a, b| {
        (a.removed, !a.name.ends_with('/'), &a.name, &a.part).cmp(&(
            b.removed,
            !b.name.ends_with('/'),
            &b.name,
            &b.part,
        ))
    });
}

impl<'m> Builder<'_, 'm> {
    /// The stations of the App, when it has a way in and an answer: then its
    /// picture follows a request.
    pub(super) fn has_request(&self, app: usize) -> bool {
        let found = self.stations(app);
        found.contains(&Station::WayIn) && found.contains(&Station::Answer)
    }

    /// The stations at or below a part, but not of another App in it.
    fn stations(&self, at: usize) -> BTreeSet<Station> {
        self.below(at)
            .into_iter()
            .chain([at])
            .flat_map(|at| self.now.part(at).stations.iter().copied())
            .collect()
    }

    /// Each part below a part, at any depth.
    pub(super) fn below(&self, at: usize) -> Vec<usize> {
        let mut list: Vec<usize> = self.now.children[at].clone();
        let mut next = 0;
        while let Some(&at) = list.get(next) {
            list.extend(&self.now.children[at]);
            next += 1;
        }
        list
    }

    /// The items directly in a part, in the order of the tree, with the
    /// removed ones last.
    pub(super) fn items(&self, at: usize) -> Vec<Item> {
        let mut items: Vec<Item> = self.now.children[at]
            .iter()
            .map(|&child| self.item(child))
            .collect();
        items.extend(self.removed(self.now.name(at)));
        in_tree_order(&mut items);
        items
    }

    fn removed(&self, holder: &StableName) -> Vec<Item> {
        let Some(before) = self.before else {
            return Vec::new();
        };
        let Some(at) = before.find(holder) else {
            return Vec::new();
        };
        before.children[at]
            .iter()
            .map(|&child| before.part(child))
            .filter(|part| self.now.find(&part.name).is_none())
            .map(|part| Item {
                part: part.name.clone(),
                look: Look::Small,
                stations: BTreeSet::new(),
                name: name_of(part),
                text: None,
                items: Vec::new(),
                rows: Vec::new(),
                more: 0,
                removed: true,
                calls: false,
            })
            .collect()
    }

    fn item(&self, at: usize) -> Item {
        let part = self.now.part(at);
        let inside: Vec<&Part> = self.below(at).iter().map(|&at| self.now.part(at)).collect();
        let stations = self.stations(at);
        let is_page = part.stations.contains(&Station::Page);
        // A folder that holds a station is open; the pages are open too,
        // with their folders.
        let opens = !self.now.children[at].is_empty()
            && (is_page || (part.stations.is_empty() && !stations.is_empty()));
        let look = if opens {
            Look::Frame
        } else if part.stations.is_empty() {
            Look::Small
        } else {
            Look::Large
        };
        Item {
            part: part.name.clone(),
            look,
            stations,
            name: name_of(part),
            text: match look {
                Look::Large => line_of(part, &inside),
                Look::Small => template_files(part, &inside),
                Look::Frame => None,
            },
            items: if opens { self.items(at) } else { Vec::new() },
            rows: if opens { self.rows(part) } else { Vec::new() },
            more: 0,
            removed: false,
            calls: self.callers.contains(&part.name)
                || inside.iter().any(|part| self.callers.contains(&part.name)),
        }
    }

    /// The files and the folders directly in a frame that are no parts:
    /// the settings, and the templates that are in no folder of their own.
    fn rows(&self, part: &Part) -> Vec<Row> {
        if !part.is_folder_part() {
            return Vec::new();
        }
        let folder = part.name.key();
        let mut names: BTreeSet<(bool, String)> = BTreeSet::new();
        for file in &part.files {
            let rest = file
                .strip_prefix(folder)
                .and_then(|rest| rest.strip_prefix('/'))
                .unwrap_or(file);
            match rest.split_once('/') {
                Some((name, _)) => names.insert((false, format!("{name}/"))),
                None => names.insert((true, rest.to_owned())),
            };
        }
        names
            .into_iter()
            .map(|(_, name)| Row {
                note: self.chooses(&format!("{folder}/{name}")),
                name,
            })
            .collect()
    }

    /// `chooses MySQL`: the database whose engine this file sets.
    fn chooses(&self, path: &str) -> Option<String> {
        let part = self.now.map.parts.iter().find(|part| {
            part.role == Role::Data
                && part.facts.iter().any(|fact| {
                    matches!(fact.name, FactName::Schema | FactName::DefaultOf)
                        && fact.value == path
                })
        })?;
        Some(format!("chooses {}", part.label))
    }
}

/// `13 files` of a folder of templates.
fn template_files(part: &Part, inside: &[&Part]) -> Option<String> {
    (part.kind.as_str() == TEMPLATE_FOLDER.value).then(|| {
        let files: usize = part.files.len() + inside.iter().map(|p| p.files.len()).sum::<usize>();
        count(files, "file", "files")
    })
}

/// Keeps at most `most` items in each frame, the stations first (33a): the
/// others are the number of the last row.
pub(super) fn cut(items: &mut Vec<Item>, rows: &mut Vec<Row>, most: usize) -> usize {
    cut_but(items, rows, most, Item::is_big)
}

/// The same for the items of the App: each folder at the top stays (D759).
pub(super) fn cut_top(items: &mut Vec<Item>, most: usize) -> usize {
    cut_but(items, &mut Vec::new(), most, |item| {
        item.is_big() || item.name.ends_with('/')
    })
}

/// The folders of a frame that call an outside service: this many stay, also
/// in a full frame, so the picture shows the service (D776).
const CALLERS: usize = 4;

fn cut_but(
    items: &mut Vec<Item>,
    rows: &mut Vec<Row>,
    most: usize,
    stays: impl Fn(&Item) -> bool,
) -> usize {
    let big = items.iter().filter(|item| stays(item)).count();
    let room = most.saturating_sub(big);
    let small = items.len() - big;
    let mut more = 0;
    // A row that says how many are not there needs its place too.
    let room = if small + rows.len() > room {
        room.saturating_sub(1)
    } else {
        room
    };
    let callers = items.iter().filter(|item| !stays(item) && item.calls);
    let room = room.max(callers.count().min(CALLERS));
    let mut order: Vec<&Item> = items.iter().filter(|item| !stays(item)).collect();
    order.sort_by_key(|item| !item.calls);
    let gone: HashSet<StableName> = order
        .into_iter()
        .skip(room)
        .map(|item| item.part.clone())
        .collect();
    more += gone.len();
    items.retain(|item| !gone.contains(&item.part));
    let left = room.saturating_sub(small);
    more += rows.len().saturating_sub(left);
    rows.truncate(left);
    for item in items {
        item.more = cut(&mut item.items, &mut item.rows, most);
    }
    more
}
