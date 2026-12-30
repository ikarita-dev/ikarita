//! The other rows of the row of a form: the tags of an item. A form shows the
//! ones that are there, and `save_m2m()` writes the ones that a person gives.

use ikarita_model::TableAccess::{Read, Write};

use super::super::classes::Own;
use super::Reader;
use crate::request::code::Id;

impl Reader<'_, '_> {
    /// A form for a row that the table has shows the others of this row, also in
    /// a field that the form declares itself.
    pub(super) fn filled(&mut self, form: Id, model: usize, line: u32) {
        for name in self.kinds.given_fields(form) {
            let own = self.kinds.models.relation(model, name, false);
            if let Some(own) = own.filter(|own| own.is_many) {
                self.add(own.to, Read, line);
                if let Some(between) = own.between {
                    self.add(between, Read, line);
                }
            }
        }
    }

    /// The rows that the form joins with its own: `save()` does it, and
    /// `save_m2m()` after a `save(commit=False)`.
    pub(super) fn with_others(&mut self, form: Own, line: u32) {
        let Some(model) = self.kinds.form_model(form.class) else {
            return;
        };
        let mut names = self.kinds.model_fields(form.class);
        names.extend(self.kinds.given_fields(form.class));
        self.chosen_rows(model, &names, line);
        // A word that is new makes a tag; a choice of the tags makes none.
        for name in names {
            let own = self.kinds.models.relation(model, name, false);
            if let Some(own) = own.filter(|own| own.is_tags)
                && self.kinds.takes_words(form.class, name)
            {
                self.add(own.to, Read, line);
                self.add(own.to, Write, line);
            }
        }
    }
}
