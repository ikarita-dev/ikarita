//! The lines of the picture of a folder to its tables and its services (33i).

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Role, StableName};

use super::files::Files;
use super::lines::{Drawn, Line, Lines, add};
use super::tables;
use super::words::REQUESTS;
use crate::flow::service_word;
use crate::request::LineLook;
use crate::request::work::Access;

/// The most services, when files outside the folder ask them.
const SERVICES: usize = 8;

type Lined = BTreeMap<(StableName, StableName), Asked>;

/// What one box asks a database.
struct Asked {
    /// The relation that says it.
    number: usize,
    is_near: bool,
    tables: BTreeMap<String, Access>,
}

impl Asked {
    fn add(&mut self, tables: &BTreeMap<String, Access>) {
        for (name, access) in tables {
            let table = self.tables.entry(name.clone()).or_default();
            *table = table.and(*access);
        }
    }
}

impl Files<'_> {
    /// The lines of the boxes outside to one database run together: they have
    /// the word of all of them, `reads and writes` and not `reads` beside it.
    pub(super) fn one_verb(&self, found: &mut Lines) {
        let mut words: BTreeMap<StableName, BTreeSet<String>> = BTreeMap::new();
        let is_beside = |pair: &(StableName, StableName)| {
            let to = self.node(&pair.1).filter(|&at| !self.index.is_folder(at));
            !self.is_own(&pair.0) && to.is_some_and(|at| self.part(at).role == Role::Data)
        };
        for (pair, line) in found.pairs.iter().filter(|(pair, _)| is_beside(pair)) {
            let word = line.look.word.clone();
            words.entry(pair.1.clone()).or_default().extend(word);
        }
        for (pair, line) in &mut found.pairs {
            let all = words.get(&pair.1).filter(|_| is_beside(pair));
            let Some(all) = all.filter(|all| all.len() > 1) else {
                continue;
            };
            // One of them does not say which tables: neither does the word.
            let is_known = !all.contains("asks");
            let word = if is_known { "reads and writes" } else { "asks" };
            line.look.word = line.look.word.take().map(|_| word.to_owned());
        }
    }

    /// The box that asks for a file: its row, else the frame around it.
    fn asker(&self, at: usize, drawn: &Drawn) -> (StableName, bool) {
        let open = || (self.part(self.open).name.clone(), false);
        let (name, is_box) = self.drawn(at, drawn).unwrap_or_else(open);
        (name, is_box)
    }

    /// The lines to the tables and to the services (33i).
    pub(super) fn add_asks(&self, drawn: &Drawn, found: &mut Lines, most: usize) {
        let mut tables: BTreeMap<(StableName, StableName), Asked> = BTreeMap::new();
        // One line of the folder says more than one from each of many rows.
        let most = if self.joins { most.min(REQUESTS) } else { most };
        for (&at, own) in &self.asks.tables {
            let Some((store, number)) = self.store(at) else {
                continue;
            };
            if self.joins && self.is_model(at) && self.own.contains(&at) {
                // The line of the folder says it for this row.
                let to = self.part(store).name.clone();
                found.pairs.remove(&(self.asker(at, drawn).0, to));
            }
            let is_near = self.own.contains(&at) || self.drawn(at, drawn).is_some();
            let from = match self.is_model(at) {
                // Each model says its table: the line is for all of them.
                true if self.own.contains(&at) => self.index.name(self.open).clone(),
                true if drawn.contains_key(self.index.name(self.group(at))) => {
                    self.index.name(self.group(at)).clone()
                }
                _ => self.asker(at, drawn).0,
            };
            let pair = (from, self.part(store).name.clone());
            let all = tables.entry(pair).or_insert_with(|| Asked {
                number,
                is_near: false,
                tables: BTreeMap::new(),
            });
            all.is_near |= is_near;
            all.add(own);
        }
        let rows: Vec<(StableName, StableName)> = tables.keys().cloned().collect();
        let joined = self.join_rows(tables, most);
        // The line of the folder says it for these rows.
        let is_said = |pair: &&_| self.joins && !joined.contains_key(*pair);
        for pair in rows.iter().filter(is_said) {
            found.pairs.remove(pair);
        }
        for (pair, asked) in joined {
            // The class of a table alone does not say who reads or writes it.
            let from = self.index.find(&pair.0);
            let is_file = from.is_some_and(|at| !self.is_folder(at));
            let word = match self.joins {
                true => {
                    let unknown = if is_file { "asks" } else { "reads and writes" };
                    tables::verb(&asked.tables).or_else(|| Some(unknown.to_owned()))
                }
                false => tables::asks(&asked.tables, false),
            };
            let line = found.pairs.entry(pair).or_default();
            if line.behind.is_empty() {
                line.behind.push(asked.number);
            }
            line.look = LineLook {
                word,
                quiet: !asked.is_near,
            };
        }
        self.add_data(drawn, found);
        // The services that the folder asks itself come first.
        let mut services: Vec<(&usize, &BTreeSet<usize>)> = self.asks.services.iter().collect();
        let is_own = |files: &BTreeSet<usize>| files.iter().any(|at| self.own.contains(at));
        services.sort_by_key(|(at, files)| (!is_own(files), **at));
        for (place, (&to, files)) in services.into_iter().enumerate() {
            if place >= SERVICES && !is_own(files) {
                found.hidden += 1;
                continue;
            }
            for &at in files.iter().filter(|at| !self.own.contains(at)) {
                let mut near = self.from(at);
                let Some(number) = near.find(|own| own.to == to).map(|own| own.number) else {
                    continue;
                };
                let (from, is_box) = self.asker(at, drawn);
                let word = service_word(&self.part(to).word);
                let look = LineLook {
                    word: word.map(str::to_owned),
                    quiet: !is_box,
                };
                add(found, (from, self.part(to).name.clone()), number, look);
            }
        }
    }

    /// A line from a row to a database or a service: the row says what it asks,
    /// and the line needs no word; else the line starts at the folder.
    pub(super) fn start_at_folder(&self, found: &mut Lines) {
        let to_ends = |(pair, line): (&(StableName, StableName), &Line)| {
            let at = self.node(&pair.0).filter(|at| *at != self.open)?;
            let to = self.node(&pair.1).filter(|at| !self.index.is_folder(*at));
            let to = self.part(to?);
            let is_store = to.role == Role::Data && !to.is_folder_part();
            let is_end = is_store || to.role == Role::Outside;
            if !is_end || !self.own.contains(&at) || line.look.quiet {
                return None;
            }
            let says = |text: String| match is_store {
                true => ["read", "write", "table", "database"]
                    .iter()
                    .any(|word| text.contains(word)),
                false => text.contains(&to.label),
            };
            Some((pair.clone(), self.row(at).text.is_some_and(says)))
        };
        let pairs: Vec<_> = found.pairs.iter().filter_map(to_ends).collect();
        for (pair, is_said) in pairs {
            let Some(line) = found.pairs.get_mut(&pair) else {
                continue;
            };
            if is_said {
                line.look.word = None;
            } else if line.look.word.is_none() {
                let line = std::mem::take(line);
                found.pairs.remove(&pair);
                let open = (self.index.name(self.open).clone(), pair.1);
                for number in line.behind {
                    add(found, open.clone(), number, line.look.clone());
                }
            }
        }
    }

    /// The lines that show from the rows to each database.
    pub(super) fn asking_rows(&self, found: &Lines) -> BTreeMap<StableName, Vec<StableName>> {
        let mut rows: BTreeMap<StableName, Vec<StableName>> = BTreeMap::new();
        let is_store = |name: &StableName| {
            let to = self.node(name).filter(|&at| !self.index.is_folder(at));
            to.map(|at| self.part(at))
                .is_some_and(|to| to.role == Role::Data && !to.is_folder_part())
        };
        for ((from, to), line) in &found.pairs {
            if self.joins && !line.look.quiet && self.is_own(from) && is_store(to) {
                rows.entry(to.clone()).or_default().push(from.clone());
            }
        }
        rows
    }

    /// A full picture has no line from its rows to the database: one line of
    /// the folder says it, or the picture looks as if the folder asks nothing.
    pub(super) fn ask_as_one(
        &self,
        asking: BTreeMap<StableName, Vec<StableName>>,
        found: &mut Lines,
    ) {
        for (store, rows) in asking {
            let pairs: Vec<_> = rows.into_iter().map(|row| (row, store.clone())).collect();
            let is_quiet = |pair| found.pairs.get(pair).is_none_or(|line| line.look.quiet);
            if !pairs.iter().all(is_quiet) {
                continue;
            }
            let mut asked: BTreeMap<String, Access> = BTreeMap::new();
            for (_, own) in self
                .asks
                .tables
                .iter()
                .filter(|(at, _)| self.own.contains(at))
            {
                for (name, access) in own {
                    let table = asked.entry(name.clone()).or_default();
                    *table = table.and(*access);
                }
            }
            let word = tables::verb(&asked).unwrap_or_else(|| "asks".to_owned());
            let look = LineLook {
                word: Some(word),
                quiet: false,
            };
            let folder = (self.index.name(self.open).clone(), store);
            let lines = pairs.iter().map(|pair| found.pairs.remove(pair));
            let lines: Vec<Line> = lines.flatten().collect();
            for line in lines {
                for number in line.behind {
                    add(found, folder.clone(), number, look.clone());
                }
            }
        }
    }

    /// The content that the files outside read for the folder, and a database
    /// whose tables the map does not know.
    fn add_data(&self, drawn: &Drawn, found: &mut Lines) {
        let known: BTreeSet<StableName> = found.pairs.keys().map(|pair| pair.1.clone()).collect();
        let used = self.uses().into_iter().filter(|own| {
            let is_out = self.own.contains(&own.from) && !self.own.contains(&own.to);
            // What the code behind a route asks is not about the routes.
            is_out
                && self.part(own.to).role == Role::Inside
                && !(self.joins && self.word(own) == Some("runs"))
                && !self.only_names(own)
        });
        let used: BTreeSet<usize> = used.map(|own| own.to).collect();
        for &at in &used {
            let row = self
                .drawn(at, drawn)
                .filter(|own| own.0 == *self.index.name(at));
            if let (Some((from, is_box)), Some(own)) = (row, self.package_store(at))
                && !known.contains(self.index.name(own.to))
            {
                let look = self.look(&own, is_box);
                add(
                    found,
                    (from, self.index.name(own.to).clone()),
                    own.number,
                    look,
                );
            }
        }
        for own in used.into_iter().flat_map(|at| self.from(at)) {
            let to = self.part(own.to);
            if to.role != Role::Data || !to.is_folder_part() && known.contains(&to.name) {
                continue;
            }
            let (from, is_box) = self.asker(own.from, drawn);
            let look = self.look(&own, is_box);
            add(found, (from, to.name.clone()), own.number, look);
        }
    }

    /// Many rows of one folder have one line to a database, from the folder:
    /// each row says what it reads.
    fn join_rows(&self, all: Lined, most: usize) -> Lined {
        let frame = |(from, to): &(StableName, StableName)| {
            let at = self.node(from)?;
            let (folder, most) = match self.own.contains(&at) || at == self.open {
                true => (self.open, most),
                false => (self.group(at), REQUESTS),
            };
            Some(((self.index.name(folder).clone(), to.clone()), most))
        };
        let mut rows: BTreeMap<(StableName, StableName), usize> = BTreeMap::new();
        for (pair, _) in all.keys().filter_map(frame) {
            *rows.entry(pair).or_default() += 1;
        }
        let mut joined = Lined::new();
        for (pair, asked) in all {
            let group = frame(&pair).filter(|(group, most)| rows[group] > *most);
            match joined.entry(group.map_or(pair, |own| own.0)) {
                Entry::Vacant(free) => {
                    free.insert(asked);
                }
                Entry::Occupied(mut own) => {
                    own.get_mut().is_near |= asked.is_near;
                    own.get_mut().add(&asked.tables);
                }
            }
        }
        joined
    }
}
