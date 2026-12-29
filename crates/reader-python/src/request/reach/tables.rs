//! The tables of the SQL text of a function (33k).

use ikarita_model::Place;
use ikarita_model::sql;

use super::super::code::{Bound, Id, Value};
use super::super::outline::Ex;
use super::{Own, Reach};

impl<'r> Reach<'_, 'r> {
    /// The text of a constant of a module or of a class: `db.execute(QUERY)`.
    /// Its place is the line that names it, in the function.
    pub(super) fn constant(&self, ex: &'r Ex, scope: Id, line: u32, own: &mut Own) {
        let Some(Value::Bound(Bound {
            value: Some(value),
            scope: at,
            each: false,
            ..
        })) = self.code.value(ex, scope, 0)
        else {
            return;
        };
        // The text of a name of the function is in the function itself.
        if at == scope {
            return;
        }
        let mut front = vec![value];
        while let Some(ex) = front.pop() {
            match ex {
                Ex::Text(..) | Ex::Sum(..) => self.sql_at(ex, at, (scope.file, line), own),
                Ex::List(all) | Ex::Either(all) => front.extend(all),
                _ => {}
            }
        }
    }

    /// The tables of a text, with the place of its code.
    pub(super) fn sql(&self, ex: &'r Ex, scope: Id, line: u32, own: &mut Own) {
        self.sql_at(ex, scope, (scope.file, line), own);
    }

    fn sql_at(&self, ex: &'r Ex, scope: Id, (file, line): (usize, u32), own: &mut Own) {
        if let Ex::Text(text, _) = ex
            && !is_sql(text)
        {
            return;
        }
        for text in self.code.texts(ex, scope) {
            if !is_sql(&text) {
                continue;
            }
            let schema = self.schema();
            let tables = sql::tables(&schema.with_ends(&text));
            let place = Place::line(self.code.paths[file], line);
            if !schema.is_empty() {
                let missing = sql::sure_tables(&text).into_iter();
                let missing = missing.filter(|table| schema.table(table).is_none());
                own.missing
                    .extend(missing.map(|table| (table, place.clone())));
            }
            // A name counts only when the repository makes the table.
            for named in &tables.named {
                if let Some(table) = schema.table(&named.table) {
                    own.tables
                        .insert((table.to_owned(), named.access, place.clone()));
                }
            }
            if tables.open && tables.complete {
                own.open.insert(place);
            }
        }
    }
}

/// True for a text that can be SQL, also for a part that has a whole query in
/// it: `EXISTS (SELECT 1 FROM people WHERE …)`.
pub(super) fn is_sql(text: &str) -> bool {
    sql::is_sql(text)
        || text
            .split_once("SELECT ")
            .is_some_and(|(_, rest)| rest.contains("FROM "))
}
