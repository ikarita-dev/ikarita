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
pub(super) fn asks(tables: &BTreeMap<String, Access>, with_count: bool) -> Option<String> {
    let all = tables
        .values()
        .fold(Access::default(), |all, own| all.and(*own));
    let verb = all.verb()?;
    Some(match (tables.keys().next(), tables.len()) {
        (Some(only), 1) => format!("{verb} {only}"),
        (_, many) if with_count => format!("{verb} {}", count(many, "table", "tables")),
        _ => verb.to_owned(),
    })
}

/// One table of a database, with the files that ask it for the folder.
#[derive(Default)]
struct Table {
    access: Access,
    files: BTreeSet<usize>,
}

impl Files<'_> {
    pub(super) fn tables(&self, at: usize) -> Option<&BTreeMap<String, Access>> {
        if self.is_folder(at) {
            return None;
        }
        self.work.asked.get(&self.part(at).code.path)
    }

    /// The store that has the tables of a file: the only database that the
    /// file or a file that it uses names, with the relation that says it.
    pub(super) fn store(&self, at: usize) -> Option<(usize, usize)> {
        let is_store = |to: usize| {
            let part = self.part(to);
            part.role == Role::Data && !part.is_folder_part()
        };
        let own = |at: usize| self.from(at).filter(|own| is_store(own.to));
        let direct = own(at).map(|own| (own.to, own.number));
        let near = self.from(at).flat_map(|used| {
            let own = own(used.to).map(|own| (own.to, own.number));
            own.collect::<Vec<_>>()
        });
        let mut found: Vec<(usize, usize)> = direct.collect();
        if found.is_empty() {
            found = near.collect();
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
        let ends = boxes.iter().filter(|item| !drawn.contains_key(&item.part));
        let ends: Vec<StableName> = ends.map(|item| item.part.clone()).collect();
        let (mut notes, mut lists) = (
            crate::flow::notes(self.index.map, &ends, 0),
            BTreeMap::new(),
        );
        let all = self.work.counts.get(&self.part(self.app).name);
        for (store, tables) in found {
            let used = tables.len();
            let name = &self.part(store).name;
            let mut lines = vec![match all {
                Some(all) if *all >= used => {
                    format!("{used} of {}", count(*all, "table", "tables"))
                }
                _ => count(used, "table", "tables"),
            }];
            // The ones that the most files ask, in the order of their names.
            let mut names: Vec<(&str, &Table)> =
                tables.iter().map(|(name, table)| (*name, table)).collect();
            names.sort_by_key(|(name, table)| (Reverse(table.files.len()), *name));
            names.truncate(MOST);
            names.sort_unstable_by_key(|(name, _)| *name);
            let line = |name: &str, table: &Table| format!("{name} · {}", table.access.state());
            lines.extend(names.iter().map(|(name, table)| line(name, table)));
            if used > MOST {
                lines.push(format!("+{} more", used - MOST));
            }
            notes.insert(name.clone(), lines.join("\n"));
            let complete: Vec<String> = tables
                .iter()
                .map(|(name, table)| match self.through(&table.files) {
                    Some(through) => format!("{} · {through}", line(name, table)),
                    None => line(name, table),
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
