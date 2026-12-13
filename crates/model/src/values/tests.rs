//! The machine values, their order and the tree of kinds (02a, 02b, 03a).

use super::{FactKind, FactName, Interface, Kind, Output, ReaderId, StoreKind};

fn texts<T: Copy>(all: &[T], text: fn(T) -> &'static str) -> Vec<&'static str> {
    all.iter().map(|value| text(*value)).collect()
}

#[test]
fn each_list_has_the_machine_values_of_the_spec_in_its_order() {
    assert_eq!(
        texts(Kind::ALL, Kind::as_str),
        [
            "crate",
            "module",
            "go-module",
            "go-package",
            "d1",
            "r2",
            "kv",
            "queue",
            "durable-object"
        ]
    );
    assert_eq!(
        texts(Output::ALL, Output::as_str),
        ["library", "binary", "worker", "desktop-app"]
    );
    assert_eq!(
        texts(Interface::ALL, Interface::as_str),
        ["rest", "mcp", "utcp", "cli", "worker", "desktop"]
    );
    assert_eq!(
        texts(FactKind::ALL, FactKind::as_str),
        [
            "cargo-dependency",
            "go-import",
            "binding",
            "use-line",
            "path"
        ]
    );
    assert_eq!(
        texts(FactName::ALL, FactName::as_str),
        [
            "binding",
            "database-name",
            "bucket-name",
            "queue-name",
            "class-name",
            "defined-in",
            "script-name",
            "environment",
            "producer",
            "consumer",
            "worker",
            "wrangler-file"
        ]
    );
    assert_eq!(
        texts(ReaderId::ALL, ReaderId::as_str),
        ["rust", "go", "wrangler"]
    );
}

#[test]
fn the_derived_order_is_the_order_of_the_spec() {
    assert!(Kind::ALL.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(Output::ALL.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(Interface::ALL.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(FactKind::ALL.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(FactName::ALL.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn each_text_is_read_back_and_an_unknown_text_is_refused() {
    for kind in Kind::ALL {
        assert_eq!(Kind::from_text(kind.as_str()), Some(*kind));
        let json = serde_json::to_string(kind).expect("written");
        assert_eq!(json, format!("\"{kind}\""));
        assert_eq!(serde_json::from_str::<Kind>(&json).expect("read"), *kind);
    }
    assert_eq!(Kind::from_text("Crate"), None);
    assert!(serde_json::from_str::<Kind>("\"package\"").is_err());
}

#[test]
fn the_data_stores_are_the_five_last_kinds() {
    let stores: Vec<Kind> = Kind::ALL
        .iter()
        .copied()
        .filter(|kind| kind.is_data_store())
        .collect();
    let from_store: Vec<Kind> = StoreKind::ALL.iter().copied().map(Kind::from).collect();
    assert_eq!(stores, from_store);
    for store in StoreKind::ALL {
        assert_eq!(Kind::from(*store).store_kind(), Some(*store));
        assert_eq!(Kind::from(*store).as_str(), store.as_str());
    }
}

#[test]
fn the_tree_of_parts() {
    let containers: Vec<(Kind, Kind)> = Kind::ALL
        .iter()
        .flat_map(|parent| Kind::ALL.iter().map(move |child| (*parent, *child)))
        .filter(|(parent, child)| parent.can_contain(*child))
        .collect();
    assert_eq!(
        containers,
        [
            (Kind::Crate, Kind::Module),
            (Kind::Module, Kind::Module),
            (Kind::GoModule, Kind::GoPackage)
        ]
    );
    let level_one: Vec<Kind> = Kind::ALL
        .iter()
        .copied()
        .filter(|kind| kind.is_level_one())
        .collect();
    assert_eq!(
        level_one,
        [
            Kind::Crate,
            Kind::GoModule,
            Kind::D1,
            Kind::R2,
            Kind::Kv,
            Kind::Queue,
            Kind::DurableObject
        ]
    );
}

#[test]
fn each_kind_belongs_to_one_reader() {
    assert_eq!(Kind::Module.reader(), ReaderId::Rust);
    assert_eq!(Kind::GoPackage.reader(), ReaderId::Go);
    assert_eq!(Kind::DurableObject.reader(), ReaderId::Wrangler);
}

#[test]
fn only_cargo_go_import_and_binding_are_exact() {
    let exact: Vec<FactKind> = FactKind::ALL
        .iter()
        .copied()
        .filter(|fact| fact.is_exact())
        .collect();
    assert_eq!(
        exact,
        [
            FactKind::CargoDependency,
            FactKind::GoImport,
            FactKind::Binding
        ]
    );
}
