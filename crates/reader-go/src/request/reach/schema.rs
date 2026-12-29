//! The tables that the repository makes, and the ones that a query names and
//! that nothing makes (33e, 39d).

use std::collections::BTreeMap;

use ikarita_model::sql::{self, Schema};
use ikarita_model::{NotLookedFor, Place};

use super::Reach;
use crate::request::gorm;
use crate::request::outline::Step;

impl Reach<'_, '_, '_> {
    /// The tables that the repository makes: the `.sql` files in the order
    /// of their paths, then the texts of the code.
    pub(super) fn schema(&self) -> &Schema {
        self.schema.get_or_init(|| {
            let mut schema = Schema::default();
            let files = self.files.all.iter();
            for path in files.filter(|path| sql::is_schema_file(path)) {
                if let Some(text) = (self.files.read)(path).filter(|text| sql::makes_tables(text)) {
                    schema.read(sql::without_down(&text));
                }
            }
            for source in &self.values.index.functions {
                // A function that undoes a migration drops its tables.
                if source.item.name.to_ascii_lowercase().starts_with("down") {
                    continue;
                }
                for step in &source.item.steps {
                    if let Step::Text(text, _) = step
                        && sql::makes_tables(text)
                    {
                        schema.read(sql::without_down(text));
                    }
                }
            }
            // The models of GORM are tables with no SQL text.
            for table in gorm::tables(self.values, self.migrated()) {
                schema.insert(&table);
            }
            schema
        })
    }

    /// The entries of the tables that no `CREATE TABLE` makes.
    pub(super) fn not_made(&self, missing: BTreeMap<String, Place>) -> Vec<NotLookedFor> {
        let paths = self.files.all.iter().copied();
        sql::not_made(missing, "go.mod", paths, self.files.read)
    }
}
