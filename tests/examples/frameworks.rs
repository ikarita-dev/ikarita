//! The table of the frameworks (39b): the map of the example repositories of
//! each framework has what the table says, and nothing that it calls `not yet`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use ikarita_core::{
    Addresses, CommentReader, CoreMap, Differs, DiskFiles, FRAMEWORKS, Framework, MapFact, WayUse,
    addresses, differs, made_levels,
};
use ikarita_exec::LanguageRunner;
use ikarita_model::{Comments, Facts, Interface, Reader, Role, TableAccess};

use super::harness::{RepoCopy, map_of, snapshot};

/// The folder `repo/` of an example.
pub fn repo_of(example: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    folder.join(example).join("repo")
}

pub fn made(example: &str) -> CoreMap {
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    map_of(&repo_of(example), &readers).expect("the map of the example")
}

/// The facts of each reader.
fn facts(example: &str) -> Vec<Facts> {
    let files = snapshot(&repo_of(example)).expect("the example can be read");
    let copy = RepoCopy::of(&files).expect("the example can be copied");
    let runner = LanguageRunner::new(&copy.tree.root).expect("a runner");
    let readers = ikarita::readers::readers();
    let all = readers.iter().map(|own| own.read(&copy.tree, &runner));
    all.map(|own| own.expect("the facts")).collect()
}

/// No comment counts here: the examples change code.
struct NoComments;

impl CommentReader for NoComments {
    fn comments(&self, paths: &[String]) -> Vec<Option<Comments>> {
        paths.iter().map(|_| None).collect()
    }
}

fn ways(example: &str, made: &CoreMap) -> Addresses {
    let files = DiskFiles::new(repo_of(example));
    addresses(made, &files, &NoComments, &BTreeSet::new()).expect("the ways")
}

/// What is different between `<example>-before` and the example.
pub fn different(example: &str) -> Differs {
    let before = format!("{example}-before");
    let first = ways(&before, &made(&before));
    differs(&first, &ways(example, &made(example)))
}

/// The numbers of the addresses of one framework, in the order of the map.
fn numbers(made: &CoreMap, pattern: &str) -> BTreeSet<u32> {
    let parts = made.map.parts.iter();
    let rest = parts.clone().flat_map(|part| &part.entry_points);
    let rest = rest.filter(|own| own.interface == Interface::Rest);
    let rest = rest.map(|own| pattern.is_empty() || own.pattern == pattern);
    // Only a page of Next.js is an address with no entry point.
    let is_page = pattern.is_empty() || pattern == "next-app-route";
    let pages = parts.flat_map(|part| part.pages.iter().map(|_| is_page));
    let all = (0..).zip(rest.chain(pages));
    all.filter(|(_, own)| *own)
        .map(|(number, _)| number)
        .collect()
}

/// The facts that the map of one example has.
fn found(own: &Framework, example: &str) -> BTreeSet<MapFact> {
    let made = made(example);
    let numbers = numbers(&made, own.pattern);
    let mut found = BTreeSet::new();
    let mut has = |fact: MapFact, is_there: bool| {
        if is_there {
            found.insert(fact);
        }
    };
    let levels = made_levels(&made, None);
    // The picture of an open App: the one of a repository with several Apps
    // has frames too, and no request.
    let apps = made.map.parts.iter().filter(|own| own.role == Role::App);
    let apps: BTreeSet<_> = apps.map(|own| &own.name).collect();
    let mut levels = levels
        .iter()
        .filter(|own| own.open.as_ref().is_some_and(|own| apps.contains(own)));
    has(
        MapFact::Path,
        !numbers.is_empty() && levels.any(|own| own.request.is_some() || own.flow.is_some()),
    );
    has(
        MapFact::ToCheck,
        made.reach.files.values().any(|file| {
            let mut runs = file.sure.iter().filter(|own| !file.listed.contains(own));
            runs.any(|own| numbers.contains(own))
        }),
    );
    let mut access: BTreeMap<TableAccess, usize> = BTreeMap::new();
    for own in facts(example) {
        let schemas: Vec<_> = own.schemas.iter().collect();
        for table in own
            .tables
            .iter()
            .filter(|own| !schemas.contains(&&own.place))
        {
            *access.entry(table.access).or_default() += 1;
        }
    }
    has(MapFact::ReadWrite, access.len() == 2);
    let mut functions = made
        .reach
        .ways
        .values()
        .flat_map(|file| file.functions.values());
    has(
        MapFact::Follow,
        functions.any(|function| {
            function.uses.iter().any(|((_, what), who)| {
                matches!(what, WayUse::Reads(_) | WayUse::Writes(_))
                    && who.sure.iter().any(|own| numbers.contains(own))
            })
        }),
    );
    has(MapFact::TableMade, !made.tables_made.is_empty());
    let mut tables = made.tables_made.iter();
    let columns = |own: &ikarita_model::TableMade| own.columns.is_some();
    has(MapFact::Columns, tables.clone().any(columns));
    has(
        MapFact::ForeignKeys,
        tables.any(|own| own.relations.as_ref().is_some_and(|own| !own.to.is_empty())),
    );
    let is_pair = repo_of(&format!("{example}-before")).is_dir();
    let is_different = if is_pair {
        let mut changed = different(example).changed.into_iter();
        changed.any(|own| {
            let mut new = own.new.iter();
            new.any(|own| matches!(own.what, WayUse::Reads(_) | WayUse::Writes(_)))
        })
    } else {
        // With no pair: a `not yet` is wrong when the map compares.
        let now = ways(example, &made);
        !own.answer(MapFact::Different).is_yes() && differs(&now, &now).follows
    };
    has(MapFact::Different, is_different);
    found
}

/// What is wrong in the row of one framework.
fn problems(own: &Framework, found: &BTreeSet<MapFact>) -> Vec<String> {
    // Where and why come from git and not from a reader: `why-check.spec.js`
    // opens changes of the examples of Rust, Rails, Django and Next.js.
    let facts = MapFact::ALL.into_iter();
    let facts = facts.filter(|fact| *fact != MapFact::WhereWhy);
    let wrong = facts.filter(|fact| own.answer(*fact).is_yes() != found.contains(fact));
    wrong
        .map(|fact| {
            let says = own.answer(fact).words();
            let has = if found.contains(&fact) { "has" } else { "does not have" };
            let (name, words) = (own.name, fact.words());
            format!("{name}: the table says \"{says}\" for \"{words}\", and no example or one example {has} it")
        })
        .collect()
}

#[test]
fn each_framework_has_what_the_table_says_and_nothing_more() {
    let mut wrong = Vec::new();
    for own in &FRAMEWORKS {
        assert!(!own.proofs.is_empty(), "{} has no example", own.name);
        let all = own.proofs.iter().flat_map(|example| found(own, example));
        wrong.extend(problems(own, &all.collect()));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_wrong_yes_and_a_wrong_not_yet_are_both_found() {
    let rails = FRAMEWORKS.iter().find(|own| own.name == "Ruby on Rails");
    let rails = rails.expect("the row");
    let right = BTreeSet::from([MapFact::Path, MapFact::ToCheck]);
    assert!(problems(rails, &right).is_empty());
    let less = BTreeSet::from([MapFact::Path]);
    assert_eq!(problems(rails, &less).len(), 1);
    let more = BTreeSet::from([MapFact::Path, MapFact::ToCheck, MapFact::Follow]);
    assert_eq!(problems(rails, &more).len(), 1);
}
