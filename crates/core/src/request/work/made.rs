//! The work of the files, made from the facts of the readers (33i).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::TableAccess;

use super::{Access, Work, type_lines, ways};
use crate::run::ReaderFacts;

/// The steps and the tables of the files, for the pictures of the folders.
fn files(found: &mut Work, all: &[ReaderFacts]) {
    for own in all.iter().flat_map(|own| &own.facts.steps) {
        let (from, to) = (&own.from.path, &own.to.path);
        if from != to {
            let own = found.steps.entry(from.clone()).or_default();
            own.insert(to.clone());
        }
    }
    let limits = all.iter().flat_map(|own| &own.facts.not_followed);
    let limits = limits.filter(|own| !own.gaps.is_empty());
    found.gaps = limits.map(|own| own.app.clone()).collect();
    let unread = all.iter().flat_map(|own| &own.facts.unread_routes);
    found.unread_routes = unread.cloned().collect();
    let helpers = all.iter().flat_map(|own| &own.facts.test_helpers);
    found.test_helpers = helpers.cloned().collect();
    found.only_types = all.iter().flat_map(type_lines).collect();
    // The file of a schema has the tables, and it asks none of them.
    let schemas = all.iter().flat_map(|own| &own.facts.schemas);
    let schemas: BTreeSet<(&str, Option<u32>)> = schemas
        .map(|place| (place.path.as_str(), place.line))
        .collect();
    for own in all.iter().flat_map(|own| &own.facts.tables) {
        if schemas.contains(&(own.place.path.as_str(), own.place.line)) {
            continue;
        }
        let tables = found.asked.entry(own.from.path.clone()).or_default();
        let access = tables.entry(own.table.clone()).or_default();
        match own.access {
            TableAccess::Read => access.reads = true,
            TableAccess::Write => access.writes = true,
        }
    }
    let only = |path: &&str| !found.asked.contains_key(*path);
    let mut paths: BTreeMap<String, usize> = BTreeMap::new();
    for path in schemas.iter().map(|(path, _)| *path).filter(only) {
        *paths.entry(path.to_owned()).or_default() += 1;
    }
    found.schemas = paths;
    for own in all.iter().flat_map(|own| &own.facts.model_tables) {
        let path = &own.path;
        if !found.schemas.contains_key(path) {
            let tables = found.models.entry(path.clone()).or_default();
            tables.insert(own.table.clone(), Access::default());
        }
    }
}

/// The work of the files, from the facts of the readers.
pub(crate) fn work(all: &[ReaderFacts]) -> Work {
    let facts = || all.iter().map(|own| &own.facts);
    let mut found = Work {
        sign_ins: facts()
            .flat_map(|own| &own.sign_ins)
            .map(|own| own.path.clone())
            .collect(),
        requests: ways::requests(all),
        ..Work::default()
    };
    files(&mut found, all);
    if found.sign_ins.is_empty() {
        return found;
    }
    for own in facts().flat_map(|own| &own.functions_to) {
        let pair = (own.from.clone(), own.to.clone());
        found.functions.insert(pair, own.count);
    }
    let mut asked: BTreeMap<&str, BTreeMap<&str, usize>> = BTreeMap::new();
    for own in facts().flat_map(|own| &own.tables) {
        let tables = asked.entry(&own.from.path).or_default();
        *tables.entry(&own.table).or_default() += 1;
    }
    for (path, tables) in asked {
        let mut tables: Vec<(&str, usize)> = tables.into_iter().collect();
        tables.sort_by_key(|(name, count)| (Reverse(*count), *name));
        let tables = tables.into_iter().map(|(name, _)| name.to_owned());
        found.tables.insert(path.to_owned(), tables.collect());
    }
    found
}
