//! What is around an open folder (33i): who asks it at the left, and at the
//! right the files that it uses, each one in its folder.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{FactKind, Role};

use super::files::Files;
use crate::request::changed::More;
use crate::request::numbers::count;
use crate::request::{Item, Look, all_items};

/// The most files of one folder outside, and of all of them.
const MOST: usize = 6;
const MOST_IN_ALL: usize = 14;
/// The most rows at the right, with the folders: with many folders, each one
/// shows fewer files, so the picture stays large.
const MOST_ROWS: usize = 20;
/// The most folders that ask the open one and that show their files.
const CALLERS: usize = 4;

/// The two sides of the picture.
#[derive(Default)]
pub(super) struct Around {
    pub left: Vec<Item>,
    pub right: Vec<Item>,
}

/// One folder outside, with the files of the lines between the two.
#[derive(Default)]
struct Group {
    /// Each file that the open folder uses, with the rows that use it.
    used: BTreeMap<usize, BTreeSet<usize>>,
    /// The files that the code only names.
    named: BTreeSet<usize>,
    callers: BTreeSet<usize>,
    first: bool,
    /// True when a file of the routes in the open folder runs its code.
    runs: bool,
}

impl Files<'_> {
    pub(super) fn around(&self, items: &[Item]) -> Around {
        let rows: Vec<usize> = all_items(items)
            .iter()
            .filter_map(|item| self.index.find(&item.part))
            .collect();
        let place = |at: usize| {
            let mut chain = self.index.chains[at].iter().rev();
            chain.find_map(|at| rows.iter().position(|row| row == at))
        };
        let mut groups: BTreeMap<usize, Group> = BTreeMap::new();
        for own in self.uses() {
            let (from, to) = (self.own.contains(&own.from), self.own.contains(&own.to));
            let other = if from { own.to } else { own.from };
            if from && to || self.part(other).role != Role::Inside || !self.is_near(other) {
                continue;
            }
            // The code of a folder that holds this one is no other place.
            if self.index.chains[self.open].contains(&other) {
                continue;
            }
            let mut group = self.group(other);
            if self.joins && to && self.names_urls(other).is_some() && !self.is_folder(other) {
                // The file of the routes is where the request comes in, also
                // when the folder uses the settings beside it.
                group = other;
            }
            let group = groups.entry(group).or_default();
            let mut found = own.relation.found.iter();
            let runs = found.any(|found| found.fact == FactKind::RunsRoute);
            group.runs |= self.joins && from && runs;
            if to {
                group.first |= runs;
                group.callers.insert(other);
            } else if self.only_names(&own) {
                group.named.insert(other);
            } else {
                let by = place(own.from).unwrap_or(usize::MAX);
                group.used.entry(other).or_default().insert(by);
            }
        }
        // The code before the routes of a folder above runs for this one too.
        for (at, found) in self.runs_above() {
            let group = groups.entry(at).or_default();
            group.first = found;
            group.callers.insert(at);
        }
        let mut around = Around::default();
        let mut order: Vec<(usize, Group)> = groups.into_iter().collect();
        let place = |group: &Group| {
            let by = group.used.values().flatten().copied();
            by.min().unwrap_or(usize::MAX)
        };
        order.sort_by_key(|(at, group)| (!group.first, place(group), *at));
        let folders = order.iter().filter(|(_, group)| !group.used.is_empty());
        let mut room = MOST_ROWS.saturating_sub(folders.count());
        room = room.clamp(MOST, MOST_IN_ALL);
        let most = MOST.min(room / 2);
        for (at, group) in order {
            if group.used.is_empty() && group.callers.is_empty() {
                continue;
            }
            // The request goes to the right, also when the code that it runs
            // uses the settings beside the routes.
            let is_left = group.callers.len() > group.used.len() && !group.runs;
            let item = self.outside(at, &group, is_left, (most, &mut room));
            match is_left {
                true => around.left.push(item),
                false => around.right.push(item),
            }
        }
        around
    }

    /// True for a part of the same App.
    fn is_near(&self, at: usize) -> bool {
        self.index.chains[at].contains(&self.app)
    }

    /// The code that runs before the routes of this folder, or of one that
    /// holds it.
    pub(super) fn runs_above(&self) -> Vec<(usize, bool)> {
        if self.url_count() == 0 {
            return Vec::new();
        }
        let chain = &self.index.chains[self.open];
        let above = chain.iter();
        let numbers = above.filter(|&&at| !self.index.is_folder(at));
        let numbers = numbers.flat_map(|&at| &self.levels.near[at]);
        let mut found = Vec::new();
        for &number in numbers {
            let relation = &self.index.map.relations[number];
            let ends = (
                self.index.find(&relation.from),
                self.index.find(&relation.to),
            );
            let (Some(from), Some(to)) = ends else {
                continue;
            };
            let mut facts = relation.found.iter();
            if chain.contains(&to)
                && !chain.contains(&from)
                && facts.any(|found| found.fact == FactKind::RunsRoute)
                && !self.is_folder(from)
                && self.index.children[from].is_empty()
            {
                found.push((from, true));
            }
        }
        found.sort_unstable();
        found.dedup();
        found
    }

    fn outside(
        &self,
        at: usize,
        group: &Group,
        is_left: bool,
        (most, room): (usize, &mut usize),
    ) -> Item {
        if !self.is_folder(at) && self.index.children[at].is_empty() {
            return self.small(at, self.path(at), self.does_outside(at));
        }
        let mut files: Vec<(usize, usize)> = match is_left {
            true => group.callers.iter().map(|&at| (0, at)).collect(),
            false => {
                let place = |by: &BTreeSet<usize>| by.first().copied().unwrap_or(usize::MAX);
                group.used.iter().map(|(&at, by)| (place(by), at)).collect()
            }
        };
        files.sort_unstable();
        // A folder with no part for its files is no row in its own frame.
        files.retain(|&(_, own)| own != at);
        if files.is_empty() {
            return self.small(at, self.path(at), self.holds(at));
        }
        // With too many of them, the ones that ask the most.
        if files.len() > most.min(*room) {
            files.sort_by_cached_key(|&(_, at)| (self.rank(at), at));
        }
        let all = files.len();
        let mut item = self.small(at, self.path(at), None);
        if let [(_, only)] = files[..]
            && is_left
            && group.first
        {
            return self.small(only, self.path(only), self.does_outside(only));
        }
        if is_left && (all > CALLERS || group.first) || *room == 0 {
            item.text = Some(match (all, is_left) {
                (1, true) => "1 file uses it".to_owned(),
                (many, true) => format!("{many} files use it"),
                (many, false) => format!("{} used here", count(many, "file", "files")),
            });
            return item;
        }
        let files: Vec<usize> = files.into_iter().map(|(_, at)| at).collect();
        let (files, more) = self.choose(&files, most.min(*room));
        *room -= files.len();
        let folder = self.path(at);
        item.look = Look::Frame;
        item.items = files
            .iter()
            .map(|&own| {
                let path = self.path(own);
                let name = path.strip_prefix(&folder).unwrap_or(&self.part(own).label);
                self.small(own, name.to_owned(), self.does_outside(own))
            })
            .collect();
        let named = if is_left {
            &BTreeSet::new()
        } else {
            &group.named
        };
        let changed = named.iter().filter(|at| self.is_changed(**at));
        item.more = More {
            count: more.count + named.len(),
            changed: more.changed + changed.count(),
        };
        let below = self.files_below(at).len();
        // The files of a folder of templates are no parts: it says how many.
        let is_whole = files.iter().chain(named).any(|&own| self.is_folder(own));
        item.text = match (is_whole, is_left) {
            (true, _) => self.holds(at),
            (_, true) => Some(format!("{all} of {below} use it")),
            _ => Some(format!("{} of {below} used here", all + group.named.len())),
        };
        item
    }

    /// The name of a file from the open folder.
    pub(super) fn name_in(&self, at: usize) -> String {
        let folder = self.path(self.open);
        let path = self.path(at);
        path.strip_prefix(&folder).unwrap_or(&path).to_owned()
    }
}
