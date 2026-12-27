//! The frames and the boxes of the picture of an App (33a, "Which folders
//! are open"): the folder of each station is open, and each part stays in
//! its folder.

use std::collections::{BTreeSet, HashSet};

use ikarita_model::{Part, Role, StableName, Station, TEMPLATE_FOLDER};

use super::changed::{Changed, Choice, More, choose};
use super::layout::has_two_columns;
use super::numbers::{count, line_of};
use super::{Item, Look, Row, folders};
use crate::levels::Index;

/// The parts that the builder reads: the map of now, and the parts of the
/// compared map that now has no longer.
pub(super) struct Builder<'a, 'm> {
    pub now: &'a Index<'m>,
    pub before: Option<&'a Index<'m>>,
    /// The parts that call an outside service.
    pub callers: HashSet<&'a StableName>,
    /// The pages that an answer to a request shows.
    pub shown: HashSet<&'a StableName>,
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

    /// True for a part of an App that has a folder that is its own routes.
    fn is_beside_whole(&self, at: usize) -> bool {
        let app = |at: usize| {
            let mut chain = self.now.chains[at].iter().rev();
            chain
                .find(|&&at| !self.now.is_folder(at) && self.now.part(at).role == Role::App)
                .copied()
        };
        let whole = [Station::WayIn, Station::Answer, Station::Page];
        let mut all = self.now.map.parts.iter();
        all.any(|part| {
            let own = || self.now.find(&part.name).and_then(app);
            part.stations == whole && own() == app(at)
        })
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
                more: More::default(),
                removed: true,
                calls: false,
                answers: false,
                declares: false,
                whole: false,
                leaf: None,
                opened: None,
                about: None,
            })
            .collect()
    }

    fn item(&self, at: usize) -> Item {
        let part = self.now.part(at);
        let inside: Vec<&Part> = self.below(at).iter().map(|&at| self.now.part(at)).collect();
        let stations = self.stations(at);
        let is_page = part.stations.contains(&Station::Page);
        let is_whole = is_page && part.stations.first() == Some(&Station::WayIn);
        // A folder that holds a station is open; the pages are open too,
        // with their folders.
        let opens = !self.now.children[at].is_empty()
            && ((is_page && (is_whole || !self.is_beside_whole(at)))
                || (part.stations.is_empty() && !stations.is_empty()));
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
            items: if opens && is_whole {
                self.leaves(at, 0)
            } else if opens {
                self.items(at)
            } else {
                Vec::new()
            },
            rows: if opens { self.rows(part) } else { Vec::new() },
            more: More::default(),
            removed: false,
            calls: self.callers.contains(&part.name)
                || inside.iter().any(|part| self.callers.contains(&part.name)),
            answers: self.shown.contains(&part.name)
                || inside.iter().any(|part| self.shown.contains(&part.name)),
            declares: false,
            whole: is_whole,
            leaf: None,
            opened: None,
            about: None,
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
                && part
                    .facts
                    .iter()
                    .any(|fact| fact.chooser().is_some_and(|own| own.path == path))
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

/// How a full frame leaves items out.
#[derive(Clone, Copy)]
pub(super) struct Cut<'a> {
    /// The most items of a frame.
    pub most: usize,
    /// The same for a frame with two columns: its folders are in the left
    /// one, which has more room (33f).
    pub beside: usize,
    /// The changes, only for the picture of the view Change.
    pub changed: Option<&'a Changed<'a>>,
}

/// The folders of a frame that call an outside service: this many stay, also
/// in a full frame, so the picture shows the service (D776).
const CALLERS: usize = 4;

impl Cut<'_> {
    /// Cuts the items of the App: each folder at the top stays (D759).
    pub(super) fn top(self, items: &mut Vec<Item>) -> More {
        let stays = |item: &Item| item.is_big() || item.name.ends_with('/');
        self.cut(self.most, items, &mut Vec::new(), "", stays)
    }

    /// Keeps at most `most` items in each frame, the stations first (33a):
    /// the others are the number of the last row.
    fn cut(
        self,
        most: usize,
        items: &mut Vec<Item>,
        rows: &mut Vec<Row>,
        folder: &str,
        stays: impl Fn(&Item) -> bool,
    ) -> More {
        let small: Vec<usize> = (0..items.len()).filter(|at| !stays(&items[*at])).collect();
        let room = most.saturating_sub(items.len() - small.len());
        // A row that says how many are not there needs its place too.
        let room = if small.len() + rows.len() > room {
            room.saturating_sub(1)
        } else {
            room
        };
        let callers = small.iter().filter(|at| items[**at].calls);
        let room = room.max(callers.count().min(CALLERS));
        let choices: Vec<Choice> = items
            .iter()
            .map(|item| Choice {
                first: item.calls,
                changed: self.changed.is_some_and(|all| all.part(&item.part)),
            })
            .collect();
        let mut order = small.clone();
        // The pages of a request come before the ones of an e-mail (33f).
        order.sort_by_key(|at| (!choices[*at].first, !items[*at].answers));
        let (shown, hidden) = choose(&choices, &order, room);
        let mut more = More {
            count: small.len().saturating_sub(shown.len()),
            changed: hidden,
        };
        let gone: HashSet<usize> = small
            .iter()
            .copied()
            .filter(|at| !shown.contains(at))
            .collect();
        keep(items, |at| !gone.contains(&at));
        let choices: Vec<Choice> = rows
            .iter()
            .map(|row| Choice {
                first: row.note.is_some(),
                changed: self
                    .changed
                    .is_some_and(|all| all.path(&format!("{folder}/{}", row.name))),
            })
            .collect();
        // The file that chooses the database stays (33a).
        let mut order: Vec<usize> = (0..rows.len()).collect();
        order.sort_by_key(|at| !choices[*at].first);
        let (shown, hidden) = choose(&choices, &order, room.saturating_sub(small.len()));
        more.count += rows.len() - shown.len();
        more.changed += hidden;
        keep(rows, |at| shown.contains(&at));
        for item in items {
            let folder = item.part.key().to_owned();
            let most = if has_two_columns(&item.items) {
                self.beside
            } else {
                self.most
            };
            if let Some(opened) = &item.opened {
                let part = |name| self.changed.is_some_and(|all| all.part(name));
                item.more.changed = opened.rest.iter().filter(|name| part(name)).count();
                continue;
            }
            if item.whole {
                item.more = folders::open(&mut item.items, self.most);
                continue;
            }
            item.more = self.cut(most, &mut item.items, &mut item.rows, &folder, Item::is_big);
        }
        more
    }
}

fn keep<T>(list: &mut Vec<T>, stays: impl Fn(usize) -> bool) {
    let mut at = 0..;
    list.retain(|_| at.next().is_some_and(&stays));
}
