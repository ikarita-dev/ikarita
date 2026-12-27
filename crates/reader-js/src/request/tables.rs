//! The tables of the schemas of an App, and the code that asks them, also through a relation of another table.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{
    Facts, GapFact, GapKind, ModelTable, PackageFact, Place, ReaderError, Stop, TableAccess,
    TableFact,
};

use super::{DRIVERS, part};
use crate::data_calls::Form;
use crate::kinds::JS_FILE;
use crate::parse::JsFile;
use crate::paths::folder_of;
use crate::resolve::Target;
use crate::run::Run;
use crate::scan::Repo;

/// The gap of a query that the map understands only in part.
pub(super) const RELATION: &str = "It also reads a relation of a table that the map cannot tell.";

/// The name of a model in the client of Prisma: `teamMember`.
fn first_small(name: &str) -> String {
    let mut letters = name.chars();
    let first = letters.next().map(|own| own.to_ascii_lowercase());
    first.into_iter().chain(letters).collect()
}

/// The tables of the schemas, and the files that ask them.
pub(super) fn add(
    repo: &Repo<'_>,
    run: &Run,
    folder: &str,
    files: &BTreeMap<&str, &JsFile>,
    facts: &mut Facts,
) -> Result<BTreeSet<String>, ReaderError> {
    let mut names: BTreeMap<(Form, String), String> = BTreeMap::new();
    // The table that a relation of a table leads to, in the names of the code.
    let mut relations: BTreeMap<(Form, String, String), String> = BTreeMap::new();
    let mut found = Vec::new();
    let mut fact = |path: &str, table: &str, access: TableAccess, line: u32, sure: bool| {
        found.push(TableFact {
            from: Stop::file(path),
            table: table.to_owned(),
            access,
            sure,
            place: Place::line(path, line),
        });
    };
    let schemas = crate::prisma::schemas(&repo.prisma, folder);
    for (path, _) in &schemas {
        for model in repo.models.get(path).into_iter().flatten() {
            let name = first_small(&model.name);
            fact(path, &model.table, TableAccess::Read, model.line, true);
            for (field, to) in &model.fields {
                relations.insert((Form::Prisma, name.clone(), field.clone()), first_small(to));
            }
            names.insert((Form::Prisma, name), model.table.clone());
        }
    }
    for (path, file) in files {
        for table in &file.tables {
            fact(path, &table.table, TableAccess::Read, table.line, true);
            facts.schemas.push(Place::line(path, table.line));
            names.insert((Form::Drizzle, table.name.clone()), table.table.clone());
        }
        for own in &file.relations {
            let key = (Form::Drizzle, own.table.clone(), own.name.clone());
            relations.insert(key, own.to.clone());
        }
    }
    let driver = facts
        .packages
        .iter()
        .filter(|own| DRIVERS.contains(&own.package.as_str()))
        .filter(|own| {
            let path = own.place.path.as_str();
            files.contains_key(path) || (own.declared && folder_of(path) == folder)
        })
        .min_by_key(|own| own.declared)
        .cloned();
    let mut asks = BTreeSet::new();
    for (path, file) in files {
        let mut first = None;
        for query in &file.queries {
            let Some(table) = names.get(&(query.form, query.name.clone())) else {
                continue;
            };
            let access = if query.writes {
                TableAccess::Write
            } else {
                TableAccess::Read
            };
            fact(path, table, access, query.line, true);
            for own in &query.with {
                let mut at = query.name.as_str();
                let mut steps = own.path.iter();
                let is_known = steps.all(|step| {
                    let to = relations.get(&(query.form, at.to_owned(), step.clone()));
                    to.inspect(|to| at = to).is_some()
                });
                match names.get(&(query.form, at.to_owned())).filter(|_| is_known) {
                    Some(table) => fact(path, table, TableAccess::Read, query.line, own.sure),
                    None if own.is_column => {}
                    None => facts.gaps.push(GapFact {
                        from: Stop::file(path),
                        place: Place::line(path, query.line),
                        text: RELATION.to_owned(),
                        kind: GapKind::Each,
                        packages: Vec::new(),
                    }),
                }
            }
            first = Some(first.map_or(query.line, |line: u32| line.min(query.line)));
        }
        let Some(line) = first else { continue };
        asks.insert((*path).to_owned());
        if let Some(driver) = &driver {
            facts.packages.push(PackageFact {
                from: part(&JS_FILE, path)?,
                place: Place::line(path, line),
                declared: false,
                ..driver.clone()
            });
        }
    }
    // The files with the schema and the ones that ask it, for the words of
    // their folder.
    let own = found.iter().map(|own| ModelTable {
        path: own.from.path.clone(),
        table: own.table.clone(),
    });
    facts.model_tables.extend(own);
    facts.tables.extend(found);
    // A file that takes only a type of the client asks nothing: the client
    // stays with the files that ask, and with the file that they import.
    let clients: BTreeSet<&str> = asks
        .iter()
        .flat_map(|path| run.resolved.get(path).into_iter().flatten())
        .filter_map(|(target, _)| match target {
            Target::File(to) => Some(to.as_str()),
            _ => None,
        })
        .collect();
    facts.packages.retain(|own| {
        let path = own.place.path.as_str();
        own.declared
            || own.package != DRIVERS[0]
            || !files.contains_key(path)
            || asks.contains(path)
            || clients.contains(path)
    });
    Ok(asks)
}
