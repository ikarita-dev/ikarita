//! The tables that the repository makes, with the place of each one (33d, 36b).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::sql::{self, Schema};
use ikarita_model::{NotLookedFor, Place, TableFact, TableMade};

use super::Files;
use super::outline::{Outline, Step, TextPart};

/// First the `.sql` files in the order in which they run, then the texts of
/// the code.
pub(super) fn schema(files: &Files<'_>, outlines: &HashMap<String, Outline>) -> Schema {
    let mut schema = Schema::default();
    for path in sql::schema_files(files.set.iter()) {
        if let Some(text) = (files.read)(path).filter(|text| sql::makes_tables(text)) {
            let place = |line: u32, _: &str| Some(Place::line(path, line + 1));
            schema.read_at(sql::without_down(&text), &place);
        }
    }
    let mut paths: Vec<&String> = outlines.keys().collect();
    paths.sort();
    for path in paths {
        let outline = &outlines[path];
        let constants = outline.constants.iter().map(|own| (&own.text, own.line));
        let steps = outline.functions.iter().flat_map(|own| &own.steps);
        let steps = steps.filter_map(|step| match step {
            Step::Text(text, line) => Some((text, *line)),
            _ => None,
        });
        for (parts, first) in constants.chain(steps) {
            for part in parts {
                let TextPart::Fixed(text) = part else {
                    continue;
                };
                if !sql::makes_tables(text) {
                    continue;
                }
                let place = |line: u32, name: &str| {
                    // A text with `\n` has more lines than the code.
                    let own = first + line;
                    let code = (files.read)(path).unwrap_or_default();
                    let line = code.lines().nth(own.saturating_sub(1) as usize);
                    let is_there = line.is_some_and(|line| line.contains(name));
                    Some(Place::line(path, if is_there { own } else { first }))
                };
                schema.read_at(text, &place);
            }
        }
    }
    schema
}

/// Where the code makes the tables that a request uses, and the ones that a
/// foreign key joins with them: the card of a table leads to each of them.
pub(super) fn tables_made<'s>(
    used: &[TableFact],
    schema: impl Fn() -> &'s Schema,
) -> Vec<TableMade> {
    let mut next: Vec<String> = used.iter().map(|own| own.table.clone()).collect();
    let (mut seen, mut found) = (BTreeSet::new(), Vec::new());
    while let Some(name) = next.pop() {
        if !seen.insert(name.to_ascii_lowercase()) {
            continue;
        }
        let Some(made) = schema().made(&name) else {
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

/// The entries of the tables that no `CREATE TABLE` makes (39d).
pub(super) fn not_made(missing: BTreeMap<String, Place>, files: &Files<'_>) -> Vec<NotLookedFor> {
    let paths = files.set.iter().map(String::as_str);
    sql::not_made(missing, "Cargo.toml", paths, files.read)
}
