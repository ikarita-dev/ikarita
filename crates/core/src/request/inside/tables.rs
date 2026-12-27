//! The tables that the drawn files ask themselves, and the words on the
//! boxes below the folder (33i).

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
        self.tables(at)?;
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

    /// The tables on the box of each database, and the words of the others.
    pub(super) fn notes(&self, drawn: &Drawn, boxes: &[PictureBox]) -> Notes {
        let mut found: BTreeMap<usize, BTreeMap<&str, Access>> = BTreeMap::new();
        for at in drawn.keys().filter_map(|name| self.index.find(name)) {
            let (Some(tables), Some((store, _))) = (self.tables(at), self.store(at)) else {
                continue;
            };
            let own = found.entry(store).or_default();
            for (table, access) in tables {
                let all = own.entry(table).or_default();
                *all = all.and(*access);
            }
        }
        let ends = boxes.iter().filter(|item| !drawn.contains_key(&item.part));
        let ends: Vec<StableName> = ends.map(|item| item.part.clone()).collect();
        let mut notes = crate::flow::notes(self.index.map, &ends, 0);
        let all = self.work.counts.get(&self.part(self.app).name);
        for (store, tables) in found {
            let used = tables.len();
            let mut lines = vec![match all {
                Some(all) if *all >= used => {
                    format!("{used} of {}", count(*all, "table", "tables"))
                }
                _ => count(used, "table", "tables"),
            }];
            let names = tables
                .iter()
                .take(if used > MOST { MOST - 1 } else { MOST });
            lines.extend(names.map(|(name, access)| format!("{name} · {}", access.state())));
            if used > MOST {
                lines.push(format!("+{} more", used + 1 - MOST));
            }
            notes.insert(self.part(store).name.clone(), lines.join("\n"));
        }
        notes
    }
}
