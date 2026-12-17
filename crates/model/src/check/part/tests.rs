//! The rules of one part that tie its fields together: the stable name and
//! the kind, the link to the code and the span (02a), the summary (02b).

use crate::map::{Map, Place, Span};
use crate::stable_name::StableName;
use crate::tests::example;
use crate::values::{Form, Role};

const CORE: usize = 0;
const STORE: usize = 1;
const D1: usize = 2;
const ORDERS: usize = 3;

/// Changes the example of 02e, and gives the problem that `check` finds.
fn problem(change: impl FnOnce(&mut Map)) -> String {
    let mut map = example::map();
    change(&mut map);
    map.check()
        .expect_err("the changed map data breaks a rule")
        .to_string()
}

fn span(first_line: u32, last_line: u32) -> Span {
    Span {
        path: "crates/shop-store/src/orders.rs".to_owned(),
        first_line,
        last_line,
    }
}

/// The example, with `orders` as a module written inside the file
/// `crates/shop-store/src/orders.rs`, at the line `line`.
fn inline_module(line: u32, span: Span) -> Map {
    let mut map = example::map();
    let orders = &mut map.parts[ORDERS];
    orders.code.line = Some(line);
    orders.span = Some(span);
    orders.files.clear();
    map
}

#[test]
fn a_module_written_inside_a_file_passes() {
    assert_eq!(inline_module(2, span(2, 3)).check(), Ok(()));
    assert_eq!(inline_module(3, span(1, 3)).check(), Ok(()));
}

#[test]
fn a_stable_name_starts_with_its_kind() {
    let found = problem(|map| map.parts[D1].name = StableName::from_text("kv:shop-production"));
    assert!(found.contains("kind"), "{found}");
    problem(|map| map.parts[D1].name = StableName::from_text("d1-shop-production"));
}

#[test]
fn a_kind_and_a_word_are_never_empty_and_a_store_has_the_plain_form() {
    let found = problem(|map| map.parts[CORE].word.clear());
    assert!(found.contains("word"), "{found}");
    let found = problem(|map| map.parts[D1].form = Form::Cut);
    assert!(found.contains("form"), "{found}");
    let found = problem(|map| {
        map.parts[D1].kind = serde_json::from_str("\"d 1\"").expect("a text");
        map.parts[D1].name = StableName::from_text("d 1:shop-production");
    });
    assert!(found.contains("machine value"), "{found}");
}

#[test]
fn an_outside_service_and_a_job_are_on_level_1_with_or_with_no_line() {
    for role in [Role::Outside, Role::Job] {
        let mut map = example::map();
        map.parts[D1].role = role;
        assert_eq!(map.check(), Ok(()));
        map.parts[D1].code.line = None;
        assert_eq!(map.check(), Ok(()));
        map.parts[D1].parent = Some(StableName::from_text("crate:shop-store"));
        assert!(map.check().is_err());
    }
}

#[test]
fn a_span_is_only_on_a_module() {
    let found = problem(|map| map.parts[CORE].span = Some(span(1, 2)));
    assert!(found.contains("only a part inside"), "{found}");
}

#[test]
fn a_span_is_in_the_file_of_code_and_contains_its_line() {
    let mut map = inline_module(2, span(2, 3));
    map.parts[ORDERS]
        .span
        .as_mut()
        .expect("a span")
        .path
        .push_str(".bak");
    assert!(map.check().is_err());
    assert!(inline_module(1, span(2, 3)).check().is_err());
    assert!(inline_module(4, span(2, 3)).check().is_err());
    assert!(inline_module(3, span(3, 2)).check().is_err());
}

#[test]
fn a_module_has_a_line_exactly_when_it_has_a_span() {
    problem(|map| map.parts[ORDERS].code.line = Some(1));
    problem(|map| {
        map.parts[ORDERS].span = Some(span(1, 3));
        map.parts[ORDERS].files.clear();
    });
}

#[test]
fn a_data_store_has_a_line_and_a_crate_has_none() {
    problem(|map| map.parts[D1].code.line = None);
    problem(|map| map.parts[CORE].code.line = Some(1));
}

#[test]
fn a_go_module_and_a_go_package_have_no_line() {
    let mut map = example::map();
    let module = &mut map.parts[CORE];
    module.name = StableName::from_text("go-module:.");
    example::set_kind(module, &example::GO_MODULE);
    module.outputs.clear();
    module.description = None;
    module.code = Place::file("go.mod");
    module.files = vec!["go.mod".to_owned()];
    map.relations
        .retain(|relation| relation.to.as_str() != "crate:shop-core");
    map.sort();
    assert_eq!(map.check(), Ok(()));
    let module = map
        .parts
        .iter_mut()
        .find(|part| part.name.as_str() == "go-module:.")
        .expect("the Go module");
    module.code.line = Some(1);
    assert!(map.check().is_err());
}

#[test]
fn the_summary_is_the_manifest_description_when_there_is_one() {
    let found = problem(|map| {
        if let Some(description) = map.parts[STORE].description.as_mut() {
            description.summary = "Reads and writes orders.".to_owned();
        }
    });
    assert!(found.contains("summary"), "{found}");
}
