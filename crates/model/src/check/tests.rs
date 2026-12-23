//! The rules of the map data that `Map::check` enforces (02a, 02b, 02c).

use crate::map::{Description, EntryPoint, Fact, Found, Map, NotLookedFor, Page, Place, Text};
use crate::stable_name::StableName;
use crate::tests::example;
use crate::values::{FactKind, FactName, Interface, Output};

/// Changes the example of 02e, and gives the problem that `check` finds.
fn problem(change: impl FnOnce(&mut Map)) -> String {
    let mut map = example::map();
    change(&mut map);
    map.check()
        .expect_err("the changed map data breaks a rule")
        .to_string()
}

fn name(text: &str) -> StableName {
    StableName::from_text(text)
}

const CORE: usize = 0;
const STORE: usize = 1;
const D1: usize = 2;
const ORDERS: usize = 3;

#[test]
fn the_example_of_02e_passes() {
    assert_eq!(example::map().check(), Ok(()));
}

#[test]
fn the_format_is_3() {
    assert!(problem(|map| map.format = 1).contains("format"));
}

#[test]
fn not_looked_for_is_never_empty() {
    problem(|map| map.not_looked_for.clear());
}

#[test]
fn parts_are_sorted_by_name_with_no_duplicate() {
    problem(|map| map.parts.swap(CORE, STORE));
    let found = problem(|map| {
        let copy = map.parts[CORE].clone();
        map.parts.insert(CORE, copy);
    });
    assert!(found.contains("crate:shop-core"), "{found}");
}

#[test]
fn a_name_and_a_label_are_never_empty() {
    problem(|map| map.parts[CORE].label.clear());
    problem(|map| {
        map.parts[CORE].name = name("");
        map.relations.clear();
    });
}

#[test]
fn a_parent_is_a_part_of_a_role_that_can_contain_the_part() {
    problem(|map| map.parts[ORDERS].parent = Some(name("crate:shop-api")));
    problem(|map| map.parts[ORDERS].parent = Some(name("d1:shop-production")));
    problem(|map| map.parts[ORDERS].parent = None);
    problem(|map| map.parts[STORE].parent = Some(name("crate:shop-core")));
}

#[test]
fn relations_are_sorted_by_from_then_to_with_no_duplicate() {
    problem(|map| map.relations.swap(1, 2));
    problem(|map| {
        let copy = map.relations[0].clone();
        map.relations.push(copy);
    });
}

#[test]
fn a_relation_names_two_parts() {
    problem(|map| map.relations[0].to = name("crate:shop-api"));
    problem(|map| map.relations[0].from = name("crate:shop-api"));
}

#[test]
fn a_relation_is_never_to_itself_to_a_container_or_to_a_part_inside() {
    problem(|map| map.relations[0].to = name("crate:shop-store"));
    problem(|map| map.relations[1].to = name("crate:shop-store"));
    problem(|map| {
        map.relations[0].to = name("module:shop-store::orders");
    });
}

#[test]
fn found_is_never_empty_and_is_sorted() {
    problem(|map| map.relations[0].found.clear());
    problem(|map| {
        let mut later = map.relations[0].found[0].clone();
        later.place.line = Some(10);
        map.relations[0].found.insert(0, later);
    });
}

#[test]
fn found_has_at_most_one_item_for_each_fact_file_and_name() {
    let found = problem(|map| {
        let mut later = map.relations[0].found[0].clone();
        later.place.line = Some(12);
        map.relations[0].found.push(later);
    });
    assert!(found.contains("fact, file and name"), "{found}");
    let mut map = example::map();
    let mut other_file = map.relations[0].found[0].clone();
    other_file.place = Place::line("crates/shop-store/src/lib.rs", 1);
    map.relations[0].found.push(other_file);
    map.relations[0].found.sort();
    assert_eq!(map.check(), Ok(()));
    let mut map = example::map();
    let mut other_name = map.relations[2].found[0].clone();
    other_name.name = Some("FILES".to_owned());
    other_name.place.line = Some(2);
    map.relations[2].found.insert(0, other_name);
    assert_eq!(map.check(), Ok(()));
}

#[test]
fn exact_follows_from_found() {
    problem(|map| map.relations[0].exact = false);
    problem(|map| map.relations[1].exact = true);
}

#[test]
fn only_the_fact_binding_has_a_name() {
    problem(|map| map.relations[2].found[0].name = None);
    problem(|map| map.relations[0].found[0].name = Some("DB".to_owned()));
    problem(|map| {
        map.relations[0].found[0] = Found {
            fact: FactKind::Binding,
            place: Place::line("crates/shop-store/src/lib.rs", 2),
            name: Some(String::new()),
        };
    });
}

#[test]
fn only_a_code_part_has_outputs_and_they_are_sorted() {
    problem(|map| map.parts[D1].outputs = vec![Output::Worker]);
    problem(|map| map.parts[CORE].outputs = vec![Output::Binary, Output::Library]);
    problem(|map| map.parts[CORE].outputs = vec![Output::Library, Output::Library]);
}

#[test]
fn the_second_form_of_an_app_and_of_a_part_inside_passes() {
    assert_eq!(go_map().check(), Ok(()));
}

fn description_of(map: &mut Map, index: usize) -> &mut Description {
    map.parts[index]
        .description
        .as_mut()
        .expect("the part has a description")
}

#[test]
fn a_description_has_a_summary_and_at_least_one_text() {
    problem(|map| description_of(map, CORE).doc_comment = None);
    problem(|map| description_of(map, CORE).summary.clear());
}

#[test]
fn a_text_is_never_empty_and_ends_on_or_after_its_first_line() {
    problem(|map| text_of(map).text.clear());
    problem(|map| text_of(map).last_line = 0);
    problem(|map| {
        let text = text_of(map);
        text.place.line = Some(3);
        text.last_line = 2;
    });
}

fn text_of(map: &mut Map) -> &mut Text {
    map.parts[STORE]
        .description
        .as_mut()
        .and_then(|d| d.doc_comment.as_mut())
        .expect("shop-store has a doc comment")
}

#[test]
fn only_an_app_has_a_manifest_description_and_a_data_store_has_none() {
    problem(|map| {
        let text = text_of(map).clone();
        if let Some(description) = map.parts[ORDERS].description.as_mut() {
            description.manifest_description = Some(text);
        }
    });
    problem(|map| {
        map.parts[D1].description = Some(Description {
            summary: "A store.".to_owned(),
            doc_comment: Some(text_of(map).clone()),
            manifest_description: None,
        });
    });
}

#[test]
fn facts_are_never_on_a_code_part_and_are_sorted() {
    problem(|map| map.parts[D1].facts.swap(0, 1));
    problem(|map| {
        map.parts[CORE].facts = vec![Fact {
            name: FactName::Binding,
            value: "DB".to_owned(),
        }];
    });
}

#[test]
fn tags_are_on_code_parts_only_and_are_sorted() {
    problem(|map| map.parts[D1].tags = vec!["worker".to_owned()]);
    problem(|map| map.parts[STORE].tags = vec!["worker".to_owned(), "axum".to_owned()]);
    problem(|map| map.parts[STORE].tags = vec![String::new()]);
}

#[test]
fn entry_points_and_pages_are_sorted() {
    let entry = |interface, label: &str| EntryPoint {
        interface,
        label: label.to_owned(),
        pattern: "axum-routes".to_owned(),
        place: Place::line("crates/shop-store/src/lib.rs", 4),
    };
    problem(|map| {
        map.parts[STORE].entry_points =
            vec![entry(Interface::Cli, "a"), entry(Interface::Rest, "b")];
    });
    let page = |label: &str| Page {
        label: label.to_owned(),
        pattern: "askama-templates".to_owned(),
        place: Place::line("crates/shop-store/src/lib.rs", 4),
    };
    problem(|map| map.parts[STORE].pages = vec![page("b.html"), page("a.html")]);
}

#[test]
fn files_are_sorted_and_each_belongs_to_at_most_one_part() {
    problem(|map| map.parts[CORE].files.reverse());
    problem(|map| map.parts[D1].files = vec!["crates/shop-api/wrangler.toml".to_owned()]);
    problem(|map| {
        map.parts[ORDERS].files = vec!["crates/shop-store/src/lib.rs".to_owned()];
    });
}

#[test]
fn each_path_has_the_form_of_the_model_and_each_line_is_from_1() {
    for bad in [
        "/crates/a.rs",
        "./crates/a.rs",
        "crates/../a.rs",
        "crates//a.rs",
        "",
    ] {
        problem(|map| map.parts[CORE].code.path = bad.to_owned());
        problem(|map| map.parts[CORE].files[0] = bad.to_owned());
    }
    problem(|map| map.parts[D1].code.line = Some(0));
    problem(|map| map.relations[0].found[0].place.line = Some(0));
}

#[test]
fn not_looked_for_is_sorted_with_no_duplicate_and_has_text() {
    problem(|map| map.not_looked_for.swap(0, 1));
    problem(|map| {
        let copy = map.not_looked_for[0].clone();
        map.not_looked_for.insert(0, copy);
    });
    problem(|map| {
        map.not_looked_for.insert(
            0,
            NotLookedFor {
                text: String::new(),
                place: None,
            },
        );
    });
}

/// A Go module with one Go package.
fn go_map() -> Map {
    let mut module = example::map().parts[CORE].clone();
    module.name = name("go-module:.");
    example::set_kind(&mut module, &example::GO_MODULE);
    module.label = "example.com/fleet".to_owned();
    module.outputs.clear();
    module.description = None;
    module.code = Place::file("go.mod");
    module.files = vec!["go.mod".to_owned()];
    let mut package = module.clone();
    package.name = name("go-package:.");
    example::set_kind(&mut package, &example::GO_PACKAGE);
    package.label = ".".to_owned();
    package.parent = Some(name("go-module:."));
    package.outputs = vec![Output::Binary];
    package.code = Place::file("main.go");
    package.files = vec!["main.go".to_owned()];
    Map {
        format: crate::map::FORMAT,
        parts: vec![module, package],
        relations: Vec::new(),
        not_looked_for: example::map().not_looked_for,
        left_out: Vec::new(),
        not_read: Vec::new(),
    }
}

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
