//! The rules of a content folder and a static folder in the map data (28a, 28b, needs 2 and 5).

use crate::map::{Fact, Map, Place};
use crate::tests::example;
use crate::values::FactName;

const CORE: usize = 0;
const D1: usize = 2;
const ORDERS: usize = 3;

/// The example with the data store as a content folder and the module as a
/// static folder (28a).
fn folders(change: impl FnOnce(&mut Map)) -> Result<(), String> {
    let fact = |name, value: &str| Fact {
        name,
        value: value.to_owned(),
    };
    let mut map = example::map();
    map.parts[D1].facts = vec![
        fact(FactName::Files, "2 .mdx"),
        fact(FactName::ShownAt, "/learn"),
    ];
    map.parts[D1].code = Place::file("content/a.mdx");
    map.parts[D1].files = vec!["content/a.mdx".to_owned(), "content/b.mdx".to_owned()];
    map.parts[ORDERS].facts = vec![
        fact(FactName::Files, "1 .svg"),
        fact(FactName::Folders, "icons"),
        fact(FactName::ServedAt, "/"),
    ];
    map.parts[ORDERS].description = None;
    change(&mut map);
    map.check().map_err(|problem| problem.to_string())
}

#[test]
fn a_folder_part_has_files_and_its_facts_and_no_description() {
    assert_eq!(folders(|_| {}), Ok(()));
    folders(|map| map.parts[D1].code.line = Some(1)).expect_err("a line");
    folders(|map| map.parts[D1].facts.clear()).expect_err("files with no fact files");
    folders(|map| map.parts[ORDERS].facts.remove(0).value.clear()).expect_err("no fact files");
    folders(|map| map.parts[ORDERS].facts[2].name = FactName::ShownAt).expect_err("shown-at");
    folders(|map| {
        map.parts[ORDERS].description = map.parts[CORE].description.clone();
    })
    .expect_err("a description");
}

#[test]
fn a_code_part_needs_a_description_unless_it_has_the_fact_files() {
    let map = example::map();
    let needs = |at: usize| map.parts[at].needs_description();
    assert!(needs(CORE) && needs(ORDERS) && !needs(D1));
    folders(|map| {
        assert!(!map.parts[ORDERS].needs_description());
        assert!(!map.parts[D1].needs_description());
        assert!(map.parts[CORE].needs_description());
    })
    .expect("valid map data");
}
