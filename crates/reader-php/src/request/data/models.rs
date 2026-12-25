//! The table of each model itself, for the names on the box of the models (33f).

use std::rc::Rc;

use ikarita_model::{ModelTable, TableFact};

use super::{Found, Own, Tables};

impl<'c> Tables<'c> {
    /// The table of each model (33f). The name of a class that other models
    /// extend proves no table: `Model` has no `models`. Its table counts when
    /// the code writes the name, or when another file uses it.
    pub(super) fn of_models(&self, all: &[Rc<Own<'c>>], found: &mut Found) {
        for own in all {
            let Some(data) = self.data(own) else {
                continue;
            };
            let is_used = |fact: &TableFact| {
                fact.sure && fact.table == data.table && fact.from.path != own.path()
            };
            let is_proven = !self.below.contains_key(own.path())
                || self.written(own).is_some()
                || found.uses.iter().any(is_used);
            if is_proven {
                found.models.push(ModelTable {
                    path: own.path().to_owned(),
                    table: data.table,
                });
            }
        }
    }
}
