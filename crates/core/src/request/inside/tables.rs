//! The tables that the files ask, and the words on the boxes below the
//! folder (33i).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Role, StableName};

use super::files::Files;
use super::lines::Drawn;
use crate::levels::PictureBox;
use crate::request::numbers::count;
use crate::request::outside::Notes;
use crate::request::work::Access;

/// The most tables that the box of a database names.
const MOST: usize = 8;

/// The verb of a use of the tables, with the name of the only one.
pub(in crate::request) fn asks(
    tables: &BTreeMap<String, Access>,
    with_count: bool,
) -> Option<String> {
    let all = tables
        .values()
        .fold(Access::default(), |all, own| all.and(*own));
    let first = tables.keys().next()?;
    // The class of a model: the map does not know which code reads it.
    let Some(verb) = all.verb() else {
        return Some(match tables.len() {
            _ if !with_count => "reads and writes".to_owned(),
            1 => format!("table {first}"),
            many => count(many, "table", "tables"),
        });
    };
    Some(match (Some(first), tables.len()) {
        (Some(only), 1) => format!("{verb} {only}"),
        (_, many) if with_count => format!("{verb} {}", count(many, "table", "tables")),
        _ => verb.to_owned(),
    })
}

/// The verb alone: the row and the box of the database name the tables.
pub(super) fn verb(tables: &BTreeMap<String, Access>) -> Option<String> {
    let all = tables.values();
    let all = all.fold(Access::default(), |all, own| all.and(*own));
    all.verb().map(str::to_owned)
}

/// The lines on the box of a database: its number, then the tables that the
/// most files ask, in the order of their names. And the line of each table.
pub(in crate::request) fn table_lines(
    head: String,
    all: &[(&str, Access, usize)],
) -> (Vec<String>, Vec<String>) {
    let line = |(name, access, _): &(&str, Access, usize)| match access.state() {
        "" => (*name).to_owned(),
        state => format!("{name} · {state}"),
    };
    let mut names: Vec<&(&str, Access, usize)> = all.iter().collect();
    names.sort_by_key(|(name, _, files)| (Reverse(*files), *name));
    names.truncate(MOST);
    names.sort_unstable_by_key(|(name, _, _)| *name);
    let mut lines = vec![head];
    lines.extend(names.into_iter().map(line));
    if all.len() > MOST {
        lines.push(format!("+{} more", all.len() - MOST));
    }
    (lines, all.iter().map(line).collect())
}

/// One table of a database, with the files that ask it for the folder.
#[derive(Default)]
struct Table {
    access: Access,
    files: BTreeSet<usize>,
}

impl Files<'_> {
    pub(super) fn tables(&self, at: usize) -> Option<&BTreeMap<String, Access>> {
        if !self.has_code(at) {
            return None;
        }
        let path = &self.part(at).code.path;
        let asked = self.work.asked.get(path);
        asked.or_else(|| self.work.models.get(path).filter(|_| self.has_models()))
    }

    /// True for an App whose reader knows the table of each model.
    pub(super) fn has_models(&self) -> bool {
        let app = self.part(self.app).name.as_str();
        app.starts_with("ruby-") || app.starts_with("php-") || self.is_python()
    }

    /// True for the class of a model: it stands for its tables.
    pub(super) fn is_model(&self, at: usize) -> bool {
        let path = &self.part(at).code.path;
        !self.work.asked.contains_key(path) && self.tables(at).is_some()
    }

    /// The tables that the class of a model stands for, also when the map
    /// knows what its code asks.
    pub(super) fn own_tables(&self, at: usize) -> Option<&BTreeMap<String, Access>> {
        if self.is_folder(at) || !self.has_models() || !self.joins && !self.is_model(at) {
            return None;
        }
        self.work.models.get(&self.part(at).code.path)
    }

    /// `table stories`, for the class of a model.
    pub(super) fn own_table(&self, at: usize) -> Option<String> {
        asks(self.own_tables(at)?, true)
    }

    /// The only SQL database of the App, with a relation that says it: the one
    /// of the App itself first.
    fn sql_store(&self) -> Option<(usize, usize)> {
        let mut found: Vec<(bool, usize, usize)> = Vec::new();
        for (to, part) in self.index.map.parts.iter().enumerate() {
            if !crate::flow::is_sql(part) {
                continue;
            }
            for &number in &self.levels.near[to] {
                if let Some((from, _)) = self.levels.ends[number]
                    && self.index.chains[from].contains(&self.app)
                {
                    found.push((from != self.app, number, to));
                }
            }
        }
        found.sort_unstable();
        let &(_, number, to) = found.first()?;
        let is_only = found.iter().all(|own| own.2 == to);
        is_only.then_some((to, number))
    }

    /// True for a file that asks a table of a model.
    fn asks_models(&self, at: usize) -> bool {
        let mut models = self.work.models.values();
        self.tables(at)
            .is_some_and(|own| models.any(|all| all.keys().any(|name| own.contains_key(name))))
    }

    /// The store that has the tables of a file: the only database that the
    /// file or a file that it uses names, with the relation that says it.
    pub(super) fn store(&self, at: usize) -> Option<(usize, usize)> {
        if self.is_model(at) {
            return self.sql_store();
        }
        let is_store = |to: usize| {
            let part = self.part(to);
            // The tables of the code are never in a cache such as Redis.
            let holds = !self.is_python() || crate::flow::is_sql(part);
            part.role == Role::Data && !part.is_folder_part() && holds
        };
        let own = |at: usize| self.from(at).filter(|own| is_store(own.to));
        let direct = own(at).map(|own| (own.to, own.number));
        let near = self.from(at).flat_map(|used| {
            let own = own(used.to).map(|own| (own.to, own.number));
            own.collect::<Vec<_>>()
        });
        let mut found: Vec<(usize, usize)> = direct.collect();
        if found.is_empty() && self.is_go() {
            // One file of a Go package opens the database for all of them.
            let files = self.beside(at);
            let all =
                files.flat_map(|at| own(at).map(|own| (own.to, own.number)).collect::<Vec<_>>());
            found = all.collect();
        }
        if found.is_empty() && self.is_python() {
            // The settings choose the database of the models: a file with SQL of
            // its own beside this one does not say which one it is.
            let only = self.sql_store();
            if only.is_some() || self.asks_models(at) {
                return only;
            }
        }
        if found.is_empty() {
            found = near.collect();
        }
        if found.is_empty() && self.joins {
            // The code names its tables and not the database.
            return self.sql_store();
        }
        let stores: BTreeSet<usize> = found.iter().map(|own| own.0).collect();
        found.first().copied().filter(|_| stores.len() == 1)
    }

    /// The words on the boxes outside, and the complete list of the tables of
    /// each database for its card.
    pub(super) fn notes(&self, drawn: &Drawn, boxes: &[PictureBox]) -> (Notes, Notes) {
        let mut found: BTreeMap<usize, BTreeMap<&str, Table>> = BTreeMap::new();
        for (&at, tables) in &self.asks.tables {
            let Some((store, _)) = self.store(at) else {
                continue;
            };
            let own = found.entry(store).or_default();
            for (name, access) in tables {
                let table = own.entry(name).or_default();
                table.access = table.access.and(*access);
                table.files.insert(at);
            }
        }
        if self.is_python() {
            // As in the first picture: the tables that the requests ask. A
            // folder of models that none asks names its own.
            for tables in found.values_mut() {
                let is_asked = |table: &Table| table.access != Access::default();
                if tables.values().any(is_asked) {
                    tables.retain(|_, table| is_asked(table));
                }
            }
        }
        let ends = boxes.iter().filter(|item| !drawn.contains_key(&item.part));
        let ends: Vec<StableName> = ends.map(|item| item.part.clone()).collect();
        let (mut notes, mut lists) = (
            crate::flow::notes(self.index.map, &ends, None),
            BTreeMap::new(),
        );
        let all = self.work.counts.get(&self.part(self.app).name);
        for (store, tables) in found {
            let used = tables.len();
            let name = &self.part(store).name;
            let head = match all {
                Some(all) if *all >= used => {
                    format!("{used} of {}", count(*all, "table", "tables"))
                }
                _ => count(used, "table", "tables"),
            };
            let named = tables.iter();
            let named = named.map(|(name, table)| (*name, table.access, table.files.len()));
            let (lines, complete) = table_lines(head, &named.collect::<Vec<_>>());
            notes.insert(name.clone(), lines.join("\n"));
            let complete: Vec<String> = complete
                .into_iter()
                .zip(tables.values())
                .map(|(line, table)| match self.through(&table.files) {
                    Some(through) => format!("{line} · {through}"),
                    None => line,
                })
                .collect();
            if used > MOST || complete[..] != lines[1..] {
                lists.insert(name.clone(), complete.join("\n"));
            }
        }
        (notes, lists)
    }

    /// `through db/bikes.ts`, when no file of the folder asks the table
    /// itself.
    fn through(&self, files: &BTreeSet<usize>) -> Option<String> {
        if files.iter().any(|at| self.own.contains(at)) {
            return None;
        }
        let mut all = files.iter();
        Some(match (all.next(), all.next()) {
            (Some(only), None) => format!("through {}", self.path(*only)),
            _ => "through other files".to_owned(),
        })
    }
}
