//! What the code of an open folder asks, also in the files with no row and
//! through the files outside of it (33i): the tables and the services, each
//! with the files that ask it.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Role, TableAccess};

use super::files::Files;
use crate::reach::Ask;
use crate::request::work::Access;

/// Each number is the one of a file.
#[derive(Default)]
pub(super) struct Asks {
    /// The tables that each file asks for this folder. A file outside can
    /// ask more tables for other folders.
    pub tables: BTreeMap<usize, BTreeMap<String, Access>>,
    /// The files that ask each service.
    pub services: BTreeMap<usize, BTreeSet<usize>>,
}

impl Files<'_> {
    pub(super) fn find_asks(&self) -> Asks {
        let mut found = Asks::default();
        for &at in &self.own {
            if let Some(own) = self.tables(at) {
                found.tables.insert(at, own.clone());
            }
            // The class of a table stands for it, also when the map knows what
            // its code asks.
            if self.joins
                && let Some(own) = self.own_tables(at)
            {
                let tables = found.tables.entry(at).or_default();
                for table in own.keys() {
                    tables.entry(table.clone()).or_default();
                }
            }
            for own in self.from(at) {
                if self.part(own.to).role == Role::Outside {
                    found.services.entry(own.to).or_default().insert(at);
                }
            }
        }
        let own = self.own.iter().filter(|at| self.has_code(**at));
        let paths = own.map(|&at| self.part(at).code.path.as_str());
        for (path, ask) in self.work.onward.asks(paths) {
            let Some(at) = self.at(path) else {
                continue;
            };
            match ask {
                Ask::Table(name, access) => {
                    let tables = found.tables.entry(at).or_default();
                    let own = tables.entry(name.clone()).or_default();
                    match access {
                        TableAccess::Read => own.reads = true,
                        TableAccess::Write => own.writes = true,
                    }
                }
                Ask::Service(name) => {
                    if let Some(to) = self.index.find(name) {
                        found.services.entry(to).or_default().insert(at);
                    }
                }
            }
        }
        // A model that the folder uses, when the map does not know what it
        // asks for this folder: its own table. The associations of a model do
        // not say that this one asks the table of the other one.
        // In Python, the map knows it: a form only names its model.
        for own in self.uses().into_iter().filter(|_| !self.is_python()) {
            if !self.own.contains(&own.from) || self.own.contains(&own.to) || !self.has_models() {
                continue;
            }
            // The place of a database can be the file of a model.
            if self.part(own.to).role != Role::Inside {
                continue;
            }
            let path = &self.part(own.to).code.path;
            if let Some(tables) = self.work.models.get(path)
                && !self
                    .work
                    .models
                    .contains_key(&self.part(own.from).code.path)
            {
                let tables = || tables.clone();
                found.tables.entry(own.to).or_insert_with(tables);
            }
        }
        found
    }
}
