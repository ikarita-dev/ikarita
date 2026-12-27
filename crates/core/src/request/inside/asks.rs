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
            for own in self.from(at) {
                if self.part(own.to).role == Role::Outside {
                    found.services.entry(own.to).or_default().insert(at);
                }
            }
        }
        // The models that the code of the folder uses. The associations of a
        // model do not say that this one asks the table of the other one.
        for own in self.uses() {
            if !self.own.contains(&own.from) || self.own.contains(&own.to) {
                continue;
            }
            if self.is_model(own.to) && !self.is_model(own.from) {
                let tables = self.tables(own.to).cloned().unwrap_or_default();
                found.tables.insert(own.to, tables);
            }
        }
        let own = self.own.iter().filter(|at| !self.is_folder(**at));
        let paths = own.map(|&at| self.part(at).code.path.as_str());
        for (path, ask) in self.work.onward.asks(paths) {
            let Some(&at) = self.levels.files.get(path) else {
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
        found
    }
}
