//! Which files of a closed folder have a row, and in which order: facts of the code only, never the name of a file.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Part, Relation, Role, StableName};

use super::{LINES, Opened, ROWS, RowLine, Work, files_in, words};
use crate::levels::Index;
use crate::request::changed::More;
use crate::request::{Item, Look};

/// The files of one folder with what they do.
pub(super) struct Files<'a> {
    index: &'a Index<'a>,
    work: &'a Work,
    folder: &'a StableName,
    all: Vec<usize>,
    /// The services that each file asks.
    pub services: BTreeMap<usize, Vec<&'a Part>>,
    /// The files that ask a database.
    asks: BTreeSet<usize>,
    /// The files of the folder that each file uses.
    uses: BTreeMap<usize, BTreeSet<usize>>,
    /// How many files of the repository use each file.
    users: BTreeMap<usize, usize>,
}

impl<'a> Files<'a> {
    /// `relations` has each one with an end in these files.
    pub(super) fn new(
        index: &'a Index<'a>,
        at: usize,
        work: &'a Work,
        relations: impl Iterator<Item = &'a Relation>,
    ) -> Self {
        let all = files_in(index, at);
        let own: BTreeSet<usize> = all.iter().copied().collect();
        let mut files = Files {
            index,
            work,
            folder: index.name(at),
            all,
            services: BTreeMap::new(),
            asks: BTreeSet::new(),
            uses: BTreeMap::new(),
            users: BTreeMap::new(),
        };
        for relation in relations {
            let (Some(from), Some(to)) = (index.find(&relation.from), index.find(&relation.to))
            else {
                continue;
            };
            if own.contains(&to) {
                *files.users.entry(to).or_default() += 1;
            }
            if !own.contains(&from) || index.is_folder(to) {
                continue;
            }
            let part = index.part(to);
            if own.contains(&to) {
                files.uses.entry(from).or_default().insert(to);
            } else if part.role == Role::Outside {
                files.services.entry(from).or_default().push(part);
            } else if part.role == Role::Data && !part.is_folder_part() && !work.is_type(relation) {
                files.asks.insert(from);
            }
        }
        files
    }

    pub(super) fn path(&self, at: usize) -> &'a str {
        &self.index.part(at).code.path
    }

    pub(super) fn signs_in(&self, at: usize) -> bool {
        self.work.sign_ins.contains(self.path(at))
    }

    pub(super) fn users(&self, at: usize) -> usize {
        self.users.get(&at).copied().unwrap_or(0)
    }

    pub(super) fn tables(&self, at: usize) -> &'a [String] {
        let tables = self.work.tables.get(self.path(at));
        tables.map_or(&[], Vec::as_slice)
    }

    pub(super) fn asks(&self, at: usize) -> bool {
        self.asks.contains(&at)
    }

    /// How many functions of a file reach another one.
    pub(super) fn functions(&self, from: usize, to: usize) -> Option<usize> {
        let pair = (self.path(from).to_owned(), self.path(to).to_owned());
        self.work.functions.get(&pair).copied()
    }

    fn uses(&self, at: usize) -> impl Iterator<Item = usize> {
        self.uses.get(&at).into_iter().flatten().copied()
    }

    fn sign_ins(&self) -> impl Iterator<Item = usize> {
        let all = self.all.iter().copied();
        all.filter(|&at| self.signs_in(at))
    }

    /// The files between a sign-in and a service: the sign-in uses the file,
    /// and does not use the file that asks the service itself.
    fn between(&self) -> BTreeSet<usize> {
        let mut found = BTreeSet::new();
        for sign_in in self.sign_ins() {
            let near: BTreeSet<usize> = self.uses(sign_in).collect();
            for &at in &near {
                let is_strong = self.signs_in(at) || self.services.contains_key(&at);
                let mut next = self.uses(at);
                if !is_strong
                    && next.any(|to| {
                        to != sign_in && self.services.contains_key(&to) && !near.contains(&to)
                    })
                {
                    found.insert(at);
                }
            }
        }
        found
    }

    /// Whether the folder says something when it is open: a way from a
    /// sign-in to a service, or two files that ask one. The first one counts
    /// more.
    pub(super) fn weight(&self) -> Option<(bool, usize)> {
        let has_way = !self.between().is_empty()
            || self.sign_ins().any(|at| {
                self.services.contains_key(&at)
                    || self.uses(at).any(|to| self.services.contains_key(&to))
            });
        (has_way || self.services.len() >= 2).then_some((has_way, self.services.len()))
    }

    /// The files of the ways in the order of the way, then the other files
    /// that ask a service.
    fn order(&self, on_way: &BTreeSet<usize>, between: &BTreeSet<usize>) -> Vec<usize> {
        fn visit(
            at: usize,
            next: &dyn Fn(usize) -> Vec<usize>,
            seen: &mut BTreeSet<usize>,
            order: &mut Vec<usize>,
        ) {
            if !seen.insert(at) {
                return;
            }
            for to in next(at) {
                visit(to, next, seen, order);
            }
            order.insert(0, at);
        }
        let next = |at: usize| {
            let mut next: Vec<usize> = self.uses(at).filter(|to| on_way.contains(to)).collect();
            // The file between is last here, so it is first on the way.
            next.sort_by_key(|to| (between.contains(to), *to));
            next
        };
        let is_between = |at: &&usize| !between.contains(at);
        let mut starts: Vec<usize> = on_way.iter().filter(is_between).copied().collect();
        starts.sort_by_key(|&at| Reverse((!self.signs_in(at), at)));
        let (mut seen, mut order) = (BTreeSet::new(), Vec::new());
        for at in starts {
            visit(at, &next, &mut seen, &mut order);
        }
        let used: BTreeSet<usize> = on_way.iter().flat_map(|&at| next(at)).collect();
        let (way, mut alone): (Vec<usize>, Vec<usize>) = order
            .into_iter()
            .partition(|&at| self.signs_in(at) || used.contains(&at) || !next(at).is_empty());
        alone.sort_unstable();
        way.into_iter().chain(alone).collect()
    }

    /// The rows, with the lines between them and the files with no row.
    pub(super) fn rows(&self) -> (Vec<Item>, Opened) {
        let between = self.between();
        let on_way: BTreeSet<usize> = self
            .sign_ins()
            .chain(self.services.keys().copied())
            .chain(between.iter().copied())
            .collect();
        let mut rows = self.order(&on_way, &between);
        rows.truncate(ROWS);
        let mut lines = Vec::new();
        for &from in &rows {
            for to in self.uses(from).filter(|to| rows.contains(to)) {
                let word = between
                    .contains(&to)
                    .then(|| words::end_of_way(self, to))
                    .flatten();
                let place = |at| rows.iter().position(|&row| row == at).unwrap_or(ROWS);
                lines.push((place(from), place(to), word));
            }
        }
        lines.sort_by_key(|(from, to, _)| (*from, *to));
        lines.truncate(LINES);
        // One line of a row says what its way does.
        let mut said = BTreeSet::new();
        for (from, _, word) in &mut lines {
            if word.is_some_and(|own| !said.insert((*from, own))) {
                *word = None;
            }
        }
        let name = |row: usize| self.index.name(rows[row]).clone();
        let lines = lines
            .into_iter()
            .map(|(from, to, word)| RowLine {
                from: name(from),
                to: name(to),
                word: word.map(str::to_owned),
            })
            .collect();
        // The files that ask the most tables, when there is room.
        let mut asks: Vec<usize> = self.asks.iter().copied().collect();
        asks.retain(|at| !rows.contains(at));
        asks.sort_by_key(|&at| (Reverse((self.tables(at).len(), self.users(at))), at));
        asks.truncate(ROWS - rows.len());
        rows.extend(asks);
        let rest = self.all.iter().filter(|at| !rows.contains(at));
        let rest = rest.map(|&at| self.index.name(at).clone()).collect();
        let items = rows.iter().map(|&at| self.item(at, &between)).collect();
        (items, Opened { lines, rest })
    }

    fn item(&self, at: usize, between: &BTreeSet<usize>) -> Item {
        let folder = self.folder.key();
        let path = self.path(at);
        let name = path
            .strip_prefix(folder)
            .map_or(path, |rest| rest.trim_start_matches('/'));
        Item {
            part: self.index.name(at).clone(),
            look: Look::Small,
            stations: BTreeSet::new(),
            name: name.to_owned(),
            text: Some(words::of(self, at, name, between.contains(&at))),
            items: Vec::new(),
            rows: Vec::new(),
            more: More::default(),
            removed: false,
            calls: self.services.contains_key(&at),
            answers: false,
            declares: false,
            whole: false,
            leaf: None,
            opened: None,
            about: None,
        }
    }

    /// The files that a file between reaches, with their services.
    pub(super) fn reached(&self, at: usize) -> impl Iterator<Item = (usize, &'a Part)> {
        self.uses(at).filter_map(|to| {
            let services = self.services.get(&to)?;
            Some((to, *services.first()?))
        })
    }
}
