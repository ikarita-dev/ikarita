//! What is around an open folder (33i): who asks it at the left, and at the
//! right the files that it uses, each one in its folder.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{FactKind, Role};

use super::crates;
use super::files::Files;
use super::ways::is_module;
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
    /// For each item at the left: a request comes in there, and how many files
    /// use the open folder.
    pub callers: Vec<(bool, usize)>,
}

/// `4 files use it`.
pub(super) fn files_use_it(files: usize) -> String {
    format!("{} it", count(files, "file uses", "files use"))
}

/// One folder outside, with the files of the lines between the two.
#[derive(Default)]
pub(super) struct Group {
    /// Each file that the open folder uses, with the rows that use it.
    used: BTreeMap<usize, BTreeSet<usize>>,
    /// The files that the code only names.
    named: BTreeSet<usize>,
    pub callers: BTreeSet<usize>,
    /// True when a request comes in there.
    pub first: bool,
    /// True when a file of the routes in the open folder runs its code.
    runs: bool,
    /// True when a file of this folder has a box of its own: a frame of the
    /// folder would not hold it.
    is_closed: bool,
    /// How many packages are in this one box.
    pub joined: usize,
}

impl Group {
    /// The request goes to the right, also when the code that it runs uses
    /// the settings beside the routes.
    pub(super) fn is_left(&self, joins: bool) -> bool {
        joins && self.first || self.callers.len() > self.used.len() && !self.runs
    }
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
        let ways = self.ways_in();
        let mut groups: BTreeMap<usize, Group> = BTreeMap::new();
        for own in self.uses() {
            let (from, to) = (self.own.contains(&own.from), self.own.contains(&own.to));
            let other = self.file_of(if from { own.to } else { own.from });
            let is_code = self.part(other).role == Role::Inside && self.is_near(other);
            if from && to || !is_code && self.other_crate(other).is_none() {
                continue;
            }
            // The code of a folder that holds this one is no other place.
            if self.index.chains[self.open].contains(&other) && self.own_file(other).is_none() {
                continue;
            }
            let mut group = self.group(other);
            // A Go file with routes can also use a package that answers none.
            let is_run = self.is_run_here(other);
            let is_way = (!self.is_go() || ways.contains(&other)) && !is_run;
            let has_urls = || self.names_urls(other).is_some();
            if self.joins && to && is_way && has_urls() && !self.is_folder(other) {
                // The file of the routes is where the request comes in, also
                // when the folder uses the settings beside it.
                group = other;
            }
            let group = groups.entry(group).or_default();
            let runs = self.runs(&own);
            group.runs |= self.joins && from && runs;
            if to {
                group.first |= runs && !is_run;
                group.callers.insert(other);
            } else if self.only_names(&own) {
                group.named.insert(other);
            } else {
                let by = place(own.from).unwrap_or(usize::MAX);
                group.used.entry(other).or_default().insert(by);
            }
        }
        for at in ways {
            if self.is_go()
                && let Some(folder) = groups.get_mut(&self.group(at))
            {
                folder.is_closed = true;
            }
            let group = groups.entry(at).or_default();
            group.first = true;
            group.callers.insert(at);
        }
        // The code before the routes of a folder above runs for this one too.
        for (at, found) in self.runs_above() {
            let group = groups.entry(at).or_default();
            group.first = found;
            group.callers.insert(at);
        }
        self.join_crates(&mut groups);
        self.join_callers_beside(&mut groups);
        let mut around = Around::default();
        let mut order: Vec<(usize, Group)> = groups.into_iter().collect();
        let place = |group: &Group| {
            let by = group.used.values().flatten().copied();
            by.min().unwrap_or(usize::MAX)
        };
        // Each handler uses many folders: the one that asks the most is first,
        // and open.
        let asks = |at: usize, group: &Group| {
            Reverse(match self.work.has_data_first(self.part(self.app)) {
                true => group.used.keys().filter(|&&at| self.asks(at)).count(),
                false if self.is_go() => self.asking(at),
                false => 0,
            })
        };
        order.sort_by_key(|(at, group)| (!group.first, asks(*at, group), place(group), *at));
        let folders = order.iter().filter(|(_, group)| !group.used.is_empty());
        let mut room = MOST_ROWS.saturating_sub(folders.count());
        room = room.clamp(MOST, MOST_IN_ALL);
        let most = MOST.min(room / 2);
        for (at, group) in order {
            if group.used.is_empty() && group.callers.is_empty() {
                continue;
            }
            let is_left = group.is_left(self.joins);
            let item = self.outside(at, &group, is_left, (most, &mut room));
            match is_left {
                true => {
                    around.left.push(item);
                    around.callers.push((group.first, group.callers.len()));
                }
                false => around.right.push(item),
            }
        }
        around
    }

    /// Many crates are in one box: the folder that holds them.
    fn join_crates(&self, groups: &mut BTreeMap<usize, Group>) {
        let crates = groups.iter().filter(|(at, group)| {
            self.other_crate(**at) == Some(**at) && !group.used.is_empty() && !group.first
        });
        let crates: Vec<usize> = crates.map(|(at, _)| *at).collect();
        if crates.len() <= crates::MOST {
            return;
        }
        for at in crates {
            if let Some(holder) = self.crate_holder(at)
                && let Some(own) = groups.remove(&at)
            {
                let by = own.used.into_values().flatten();
                let all = groups.entry(holder).or_default();
                all.used.entry(at).or_default().extend(by);
            }
        }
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
        if self.joins && self.index.is_folder(at) && self.other_crate(at).is_none() {
            let mut crates = group.used.keys();
            if crates.any(|&own| self.other_crate(own) == Some(own)) {
                return self.crates_frame(at, &group.used);
            }
        }
        if group.joined > 0 {
            return self.others_row(at, group);
        }
        if self.other_crate(at) == Some(at) {
            return self.crate_row(at, is_left.then_some(group.callers.len()));
        }
        let is_above = self.index.chains[self.open].contains(&at);
        if let Some(item) = is_above
            .then(|| self.file_item(at, self.file_path(at), self.does_outside_itself(at)))
            .flatten()
        {
            return item;
        }
        if !self.is_folder(at) && (is_module(self.part(at)) || self.index.children[at].is_empty()) {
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
        let count_all = files.len();
        files.retain(|&(_, own)| own != at);
        let own = (files.len() < count_all && self.own_file(at).is_some())
            .then(|| self.file_row(at))
            .flatten();
        if files.is_empty() {
            return self.small(at, self.path(at), self.holds_in_all(at));
        }
        // With too many of them, the ones that ask the most.
        if files.len() > most.min(*room) {
            files.sort_by_cached_key(|&(_, at)| (self.rank(at), at));
        }
        if self.is_go() {
            self.askers_first(&mut files);
        }
        let all = files.len();
        let mut item = self.small(at, self.path(at), None);
        if let [(_, only)] = files[..]
            && is_left
            // The package in the folder of the App has no name: its file has.
            && (group.first || self.is_go() && self.index.name(at).key() == self.index.name(self.app).key())
        {
            return self.small(only, self.path(only), self.does_outside(only));
        }
        if is_left && (all > CALLERS || group.first) || *room == 0 || group.is_closed {
            item.text = Some(match (all, is_left) {
                (many, true) => files_use_it(many),
                (many, false) => format!("{} used here", count(many, "file", "files")),
            });
            return item;
        }
        let files: Vec<usize> = files.into_iter().map(|(_, at)| at).collect();
        let used = self.packages_used(files.iter().chain(&group.named), is_left);
        let (files, more) = self.choose(&files, most.min(*room));
        *room -= files.len();
        let folder = self.path(at);
        item.look = Look::Frame;
        let shown = files.iter().map(|&own| {
            let path = self.path(own);
            let name = path.strip_prefix(&folder).unwrap_or(&self.part(own).label);
            self.small(own, name.to_owned(), self.does_outside(own))
        });
        item.items = own.into_iter().chain(shown).collect();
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
            (true, _) if self.is_go() => Some(used),
            (true, _) => self.holds_in_all(at),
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
