//! What a file only names (33i, "Python"): the tables of its models, and the
//! names of a library that ask nothing.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{ModelTable, Place};

use super::code::Code;
use super::django::Models;
use super::orm::Tables;
use super::outline::{Bind, Ex, Outline};
use crate::parse::{Import, Named};

/// The database code of Django: only these names of it do something. The
/// others say what a table or a query is.
const DJANGO: &str = "django.db";
const DOES: [&str; 5] = [
    "backends",
    "connection",
    "connections",
    "router",
    "transaction",
];

/// The tables of the classes of each file.
pub(super) fn model_tables(
    code: &Code<'_>,
    orm: &Tables<'_>,
    models: &Models<'_>,
) -> Vec<ModelTable> {
    let own = orm.all.iter().map(|own| (own.file, own.name.as_str()));
    let made = models.made().filter(|own| own.class.is_some());
    let all: BTreeSet<(usize, &str)> = own.chain(made.map(|own| (own.at.0, own.name))).collect();
    let all = all.into_iter().map(|(file, table)| ModelTable {
        path: code.paths[file].to_owned(),
        table: table.to_owned(),
    });
    all.collect()
}

/// The imports of a library whose names the code only writes as an
/// error, and the ones of Django that say what a query is. `with_tables` has the files with a table of their own.
pub(super) fn only_types(code: &Code<'_>, with_tables: &[ModelTable]) -> Vec<Place> {
    let with_tables: BTreeSet<&str> = with_tables.iter().map(|own| own.path.as_str()).collect();
    let mut found = Vec::new();
    for (path, outline) in code.paths.iter().zip(&code.outlines) {
        let Some(file) = code.look.file(path).filter(|_| !outline.over) else {
            continue;
        };
        let mut libraries: BTreeMap<&str, Vec<&Import>> = BTreeMap::new();
        for own in file.imports.iter().filter(|own| own.level == 0) {
            let library = own.module.split('.').next().unwrap_or_default();
            // The rest of Django is no database.
            if library != "django" || full_names(own).any(|full| is_django(&full)) {
                libraries.entry(library).or_default().push(own);
            }
        }
        for (library, imports) in libraries {
            let is_type = !with_tables.contains(path)
                && match library {
                    "django" => imports
                        .iter()
                        .all(|own| full_names(own).all(|full| is_type(&full))),
                    _ => !is_used(outline, library),
                };
            if is_type {
                let lines = imports.iter().map(|own| own.line);
                found.extend(lines.map(|line| Place::line(path, line)));
            }
        }
    }
    found
}

/// Each full name that an import can give: `django.db.models`.
fn full_names(import: &Import) -> impl Iterator<Item = String> {
    let names = match &import.named {
        Named::Names(names) => names.as_slice(),
        Named::Module | Named::Star => &[],
    };
    let whole = names.is_empty().then(|| import.module.clone());
    let names = names.iter();
    whole
        .into_iter()
        .chain(names.map(|name| format!("{}.{name}", import.module)))
}

fn is_django(full: &str) -> bool {
    full.strip_prefix(DJANGO)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

fn is_type(full: &str) -> bool {
    let Some(rest) = full.strip_prefix(DJANGO) else {
        return true;
    };
    let first = rest.trim_start_matches('.').split('.').next();
    first.is_some_and(|first| !first.is_empty() && !DOES.contains(&first))
}

/// True when the code runs, gives or extends something of a library.
fn is_used(outline: &Outline, library: &str) -> bool {
    let mut names = BTreeSet::new();
    let binds = outline.functions.iter().flat_map(|own| &own.binds);
    for (name, bind) in binds {
        if let Bind::Import(full) = bind
            && full.split('.').next() == Some(library)
        {
            names.insert(name.as_str());
        }
    }
    let value = |bind: &'_ Bind| match bind {
        Bind::Value(ex, of) => [ex.clone(), of.clone()],
        Bind::With(ex) | Bind::Each(ex) => [Some(ex.clone()), None],
        _ => [None, None],
    };
    let mut front: Vec<Ex> = Vec::new();
    for own in &outline.functions {
        let all = own.runs.iter().chain(&own.decorators).chain(&own.gives);
        front.extend(all.cloned());
        front.extend(own.binds.iter().flat_map(|own| value(&own.1)).flatten());
        front.extend(own.parameters.iter().filter_map(|own| own.value.clone()));
        // A connection that the function gets: `conn: Connection`.
        front.extend(own.parameters.iter().filter_map(|own| own.of.clone()));
        front.extend(own.gives_type.clone());
    }
    for own in &outline.classes {
        front.extend(own.bases.iter().cloned());
        front.extend(own.fields.iter().flat_map(|own| value(&own.1)).flatten());
        front.extend(own.sets.iter().flat_map(|own| value(&own.2)).flatten());
    }
    uses(&front.iter().collect::<Vec<_>>(), &names)
}

fn uses(all: &[&Ex], names: &BTreeSet<&str>) -> bool {
    let mut front = all.to_vec();
    while let Some(ex) = front.pop() {
        match ex {
            Ex::Name(name) if names.contains(name.as_str()) && !is_error(name) => return true,
            // `except sqlite3.IntegrityError`.
            Ex::Field(on, name)
                if matches!(&**on, Ex::Name(own) if names.contains(own.as_str()))
                    && is_error(name) => {}
            Ex::Call(call) => {
                if first(&call.callee).is_some_and(|own| names.contains(own)) {
                    return true;
                }
                front.extend(ex.inner());
            }
            ex => front.extend(ex.inner()),
        }
    }
    false
}

/// `sqlite3` of `sqlite3.connect`.
fn first(ex: &Ex) -> Option<&str> {
    match ex {
        Ex::Name(name) => Some(name),
        Ex::Field(on, _) => first(on),
        _ => None,
    }
}

fn is_error(name: &str) -> bool {
    name.ends_with("Error") || name.ends_with("Exception")
}
