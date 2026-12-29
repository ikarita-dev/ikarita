//! The tables that the repository makes, with the place of each one (33d, 36b).

use std::collections::BTreeSet;

use ikarita_model::Place;
use ikarita_model::sql::{self, Schema};
use ikarita_model::{TableFact, TableMade};

use super::code::{Code, Id};
use super::orm::{self, Tables};
use super::outline::{Bind, Ex};
use crate::describe;
use crate::parse::Class;

/// First the `.sql` files in the order in which they run, then the texts of
/// the code, in the order of each file.
pub(super) fn schema<'r>(
    code: &Code<'r>,
    orm: &Tables<'r>,
    files: &[String],
    read: &dyn Fn(&str) -> Option<String>,
) -> Schema {
    let mut schema = Schema::default();
    for path in sql::schema_files(files.iter()) {
        if let Some(text) = read(path).filter(|text| sql::makes_tables(text)) {
            let place = |line: u32, _: &str| Some(Place::line(path, line + 1));
            schema.read_at(sql::without_down(&text), &place);
        }
    }
    for (file, path) in code.paths.iter().enumerate() {
        let mut texts: Vec<(u32, String)> = Vec::new();
        for (at, own) in code.outlines[file].functions.iter().enumerate() {
            let mut front: Vec<&Ex> = own.runs.iter().collect();
            let fields = code.outlines[file].classes.iter();
            let fields = fields.filter(|own| own.around == at);
            front.extend(
                fields
                    .flat_map(|own| &own.fields)
                    .filter_map(|own| match &own.1 {
                        Bind::Value(value, _) => value.as_ref(),
                        _ => None,
                    }),
            );
            while let Some(ex) = front.pop() {
                match ex {
                    Ex::Text(text, line) if sql::makes_tables(text) => {
                        texts.push((*line, text.clone()));
                    }
                    Ex::Sum(parts, line) => {
                        let has =
                            |own: &Ex| matches!(own, Ex::Text(text, _) if sql::makes_tables(text));
                        if parts.iter().any(has) {
                            let all = code.texts(ex, Id { file, at });
                            texts.extend(all.into_iter().map(|own| (*line, own)));
                        }
                        front.extend(parts.iter().filter(|own| !matches!(own, Ex::Text(..))));
                    }
                    ex => front.extend(ex.inner()),
                }
            }
        }
        texts.sort();
        texts.dedup();
        let lines = std::cell::OnceCell::new();
        for (first, text) in texts {
            let place = |line: u32, name: &str| {
                // A text with `\n` has more lines than the code.
                let own = first + line;
                let source = lines.get_or_init(|| read(path).unwrap_or_default());
                let line = source.lines().nth(own.saturating_sub(1) as usize);
                let is_there = line.is_some_and(|line| line.contains(name));
                Some(Place::line(path, if is_there { own } else { first }))
            };
            schema.read_at(&text, &place);
        }
    }
    // The classes of SQLAlchemy and SQLModel. A table that SQL makes too keeps
    // the columns of the SQL.
    for own in &orm.all {
        let place = Place::line(code.paths[own.file], own.line);
        if schema.table(&own.name).is_some() {
            schema.make(&own.name, place, None);
        } else {
            schema.read_at(&orm::sql(code, own), &|_, _| Some(place.clone()));
        }
        let class = own.class.map(|id| code.class(id));
        let words = class.and_then(|class| {
            let file = code.look.file(code.paths[own.file])?;
            let mut all = file.classes.iter();
            let of = |own: &&Class| own.name == class.name && own.line == class.line;
            describe::of_table(code.paths[own.file], all.find(of)?)
        });
        if let Some(words) = words {
            schema.class_words(&own.name, &words.text, words.place);
        }
    }
    schema
}

/// Where the code makes the tables that a request uses, and the ones that a
/// foreign key joins with them.
pub(super) fn tables_made(used: &[TableFact], schema: &Schema) -> Vec<TableMade> {
    let mut next: Vec<String> = used.iter().map(|own| own.table.clone()).collect();
    let (mut seen, mut found) = (BTreeSet::new(), Vec::new());
    while let Some(name) = next.pop() {
        if !seen.insert(name.to_ascii_lowercase()) {
            continue;
        }
        let Some(made) = schema.made(&name) else {
            continue;
        };
        if let Some(own) = &made.relations {
            next.extend(own.to.iter().chain(&own.from).cloned());
        }
        found.push(made);
    }
    found.sort_by(|a, b| a.table.cmp(&b.table));
    found
}
