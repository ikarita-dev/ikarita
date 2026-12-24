//! The rules of order and of equal items of the map data (02a, 02b, 02c).

use super::{EntryPoint, Fact, Found, Map, NotLookedFor, Page, Place};
use crate::tests::example;
use crate::values::{FactKind, FactName, Interface, Output};

fn sorted<T: Ord + Clone>(list: &[T]) -> Vec<T> {
    let mut list = list.to_vec();
    list.sort();
    list
}

#[test]
fn a_shuffled_example_sorts_back_to_the_example() {
    let mut map = example::map();
    map.parts.reverse();
    map.relations.reverse();
    map.not_looked_for.reverse();
    for part in &mut map.parts {
        part.facts.reverse();
        part.files.reverse();
    }
    map.relations[0].exact = false;
    map.sort();
    assert_eq!(map, example::map());
}

#[test]
fn outputs_follow_the_table_of_02a() {
    let list = [
        Output::DesktopApp,
        Output::Worker,
        Output::Binary,
        Output::Library,
    ];
    assert_eq!(
        sorted(&list),
        [
            Output::Library,
            Output::Binary,
            Output::Worker,
            Output::DesktopApp
        ]
    );
}

#[test]
fn facts_sort_by_name_in_the_table_of_02a_then_by_value() {
    let fact = |name, value: &str| Fact {
        name,
        value: value.to_owned(),
    };
    let list = [
        fact(FactName::WranglerFile, "a/wrangler.toml"),
        fact(FactName::Environment, "staging"),
        fact(FactName::Environment, "preview"),
        fact(FactName::Binding, "DB"),
    ];
    assert_eq!(
        sorted(&list),
        [
            fact(FactName::Binding, "DB"),
            fact(FactName::Environment, "preview"),
            fact(FactName::Environment, "staging"),
            fact(FactName::WranglerFile, "a/wrangler.toml"),
        ]
    );
}

#[test]
fn entry_points_sort_by_interface_then_label_then_place() {
    let entry = |interface, label: &str, line| EntryPoint {
        page: None,
        interface,
        label: label.to_owned(),
        pattern: "p".to_owned(),
        place: Place::line("src/main.rs", line),
    };
    let list = [
        entry(Interface::Desktop, "command a", 1),
        entry(Interface::Cli, "shop", 1),
        entry(Interface::Rest, "POST /orders", 2),
        entry(Interface::Rest, "GET /products", 9),
        entry(Interface::Rest, "GET /products", 3),
        entry(Interface::Mcp, "tool a", 1),
    ];
    assert_eq!(
        sorted(&list),
        [
            entry(Interface::Rest, "GET /products", 3),
            entry(Interface::Rest, "GET /products", 9),
            entry(Interface::Rest, "POST /orders", 2),
            entry(Interface::Mcp, "tool a", 1),
            entry(Interface::Cli, "shop", 1),
            entry(Interface::Desktop, "command a", 1),
        ]
    );
}

#[test]
fn pages_sort_by_label_then_place() {
    let page = |label: &str, line| Page {
        label: label.to_owned(),
        pattern: "p".to_owned(),
        place: Place::line("src/pages.rs", line),
    };
    let list = [
        page("pages/b.html", 1),
        page("pages/a.html", 7),
        page("pages/a.html", 2),
    ];
    assert_eq!(
        sorted(&list),
        [
            page("pages/a.html", 2),
            page("pages/a.html", 7),
            page("pages/b.html", 1)
        ]
    );
}

#[test]
fn found_sorts_by_fact_then_path_then_line_then_name_with_null_first() {
    let found = |fact, path: &str, line: Option<u32>, name: Option<&str>| Found {
        fact,
        place: Place {
            path: path.to_owned(),
            line,
        },
        name: name.map(str::to_owned),
    };
    let list = [
        found(FactKind::Path, "a.rs", Some(1), None),
        found(FactKind::UseLine, "a.rs", Some(1), None),
        found(FactKind::Binding, "b.rs", Some(1), Some("DB")),
        found(FactKind::Binding, "a.rs", Some(4), Some("KV")),
        found(FactKind::Binding, "a.rs", Some(4), Some("DB")),
        found(FactKind::GoImport, "a.go", Some(3), None),
        found(FactKind::CargoDependency, "Cargo.toml", Some(9), None),
        found(FactKind::CargoDependency, "Cargo.toml", None, None),
    ];
    assert_eq!(
        sorted(&list),
        [
            found(FactKind::CargoDependency, "Cargo.toml", None, None),
            found(FactKind::CargoDependency, "Cargo.toml", Some(9), None),
            found(FactKind::GoImport, "a.go", Some(3), None),
            found(FactKind::Binding, "a.rs", Some(4), Some("DB")),
            found(FactKind::Binding, "a.rs", Some(4), Some("KV")),
            found(FactKind::Binding, "b.rs", Some(1), Some("DB")),
            found(FactKind::UseLine, "a.rs", Some(1), None),
            found(FactKind::Path, "a.rs", Some(1), None),
        ]
    );
}

#[test]
fn not_looked_for_sorts_by_text_then_place_with_null_first() {
    let entry = |text: &str, place: Option<Place>| NotLookedFor {
        text: text.to_owned(),
        place,
    };
    let list = [
        entry("files with a syntax error", Some(Place::file("b.rs"))),
        entry("files with a syntax error", Some(Place::line("a.rs", 2))),
        entry("files with a syntax error", Some(Place::file("a.rs"))),
        entry("calls over the network", None),
        entry("SQL tables", None),
    ];
    assert_eq!(
        sorted(&list),
        [
            entry("SQL tables", None),
            entry("calls over the network", None),
            entry("files with a syntax error", Some(Place::file("a.rs"))),
            entry("files with a syntax error", Some(Place::line("a.rs", 2))),
            entry("files with a syntax error", Some(Place::file("b.rs"))),
        ]
    );
}

#[test]
fn equal_items_are_one_item() {
    let mut map = example::map();
    let store = &mut map.parts[1];
    store.tags = vec![
        "worker".to_owned(),
        "Axum".to_owned(),
        "worker".to_owned(),
        "axum".to_owned(),
    ];
    store.outputs = vec![Output::Library, Output::Library];
    let found = map.relations[0].found[0].clone();
    map.relations[0].found.push(found);
    let entry = map.not_looked_for[0].clone();
    map.not_looked_for.push(entry);
    map.sort();
    assert_eq!(map.parts[1].tags, ["Axum", "axum", "worker"]);
    assert_eq!(map.parts[1].outputs, [Output::Library]);
    assert_eq!(map.relations[0].found.len(), 1);
    assert_eq!(map.not_looked_for, example::map().not_looked_for);
}

#[test]
fn sort_keeps_the_lowest_line_of_each_fact_file_and_name() {
    let mut map = example::map();
    let found = &mut map.relations[2].found;
    let mut later = found[0].clone();
    later.place.line = Some(20);
    let mut whole_file = found[0].clone();
    whole_file.place.line = None;
    let mut other_name = found[0].clone();
    other_name.name = Some("FILES".to_owned());
    other_name.place.line = Some(30);
    let mut other_file = found[0].clone();
    other_file.place = Place::line("crates/shop-store/src/lib.rs", 40);
    found.extend([later, other_name.clone(), other_file.clone()]);
    found.insert(0, whole_file.clone());
    map.sort();
    assert_eq!(map.relations[2].found, [other_file, whole_file, other_name]);
    let mut map = example::map();
    let mut later = map.relations[0].found[0].clone();
    later.place.line = Some(20);
    map.relations[0].found.insert(0, later);
    map.sort();
    assert_eq!(map, example::map());
}

#[test]
fn sort_sets_exact_from_found() {
    let mut map: Map = example::map();
    map.relations[1].exact = true;
    map.relations[0].exact = false;
    map.sort();
    assert!(map.relations[0].exact);
    assert!(!map.relations[1].exact);
}
