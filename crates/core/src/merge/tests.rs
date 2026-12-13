//! The merge of the relations (07a, "The merge of the relations"; 02b).

use std::collections::HashMap;

use ikarita_model::{FactKind, Found, Place, Relation, StableName};

use super::{Use, merge};
use crate::tests::name;

/// The tree of the tests: crate:a holds a::m, which holds a::m::n; crate:b
/// holds b::x.
fn parents() -> HashMap<StableName, Option<StableName>> {
    [
        ("crate:a", None),
        ("module:a::m", Some("crate:a")),
        ("module:a::m::n", Some("module:a::m")),
        ("crate:b", None),
        ("module:b::x", Some("crate:b")),
        ("d1:db", None),
    ]
    .into_iter()
    .map(|(part, parent)| (name(part), parent.map(name)))
    .collect()
}

fn fact(from: &str, to: &str, fact: FactKind, place: Place) -> Use {
    let binding = fact == FactKind::Binding;
    Use {
        from: name(from),
        to: name(to),
        fact,
        place,
        name: binding.then(|| "DB".to_owned()),
    }
}

fn found(fact: FactKind, place: Place) -> Found {
    let binding = fact == FactKind::Binding;
    Found {
        fact,
        place,
        name: binding.then(|| "DB".to_owned()),
    }
}

#[test]
fn a_fact_to_itself_to_a_container_or_to_a_part_inside_is_dropped() {
    let at = Place::line("src/m/n.rs", 1);
    let uses = vec![
        fact(
            "module:a::m::n",
            "module:a::m::n",
            FactKind::Path,
            at.clone(),
        ),
        fact("module:a::m::n", "module:a::m", FactKind::Path, at.clone()),
        fact("module:a::m::n", "crate:a", FactKind::UseLine, at.clone()),
        fact("crate:a", "module:a::m::n", FactKind::Path, at.clone()),
        fact("module:a::m", "module:a::m::n", FactKind::Path, at.clone()),
    ];
    assert_eq!(merge(uses, &parents()), Vec::<Relation>::new());
}

#[test]
fn a_part_of_a_different_tree_is_not_dropped() {
    let at = Place::line("src/m.rs", 1);
    let relations = merge(
        vec![fact(
            "module:a::m",
            "module:b::x",
            FactKind::Path,
            at.clone(),
        )],
        &parents(),
    );
    assert_eq!(
        relations,
        [Relation {
            from: name("module:a::m"),
            to: name("module:b::x"),
            exact: false,
            found: vec![found(FactKind::Path, at)],
        }]
    );
}

#[test]
fn the_facts_of_a_pair_make_one_relation_with_the_lowest_line_of_each_triple() {
    let uses = vec![
        fact(
            "crate:a",
            "crate:b",
            FactKind::UseLine,
            Place::line("src/lib.rs", 9),
        ),
        fact(
            "crate:a",
            "crate:b",
            FactKind::UseLine,
            Place::line("src/lib.rs", 4),
        ),
        fact(
            "crate:a",
            "crate:b",
            FactKind::Path,
            Place::line("src/lib.rs", 2),
        ),
        fact(
            "crate:a",
            "crate:b",
            FactKind::Path,
            Place::file("src/lib.rs"),
        ),
        fact(
            "crate:a",
            "crate:b",
            FactKind::Path,
            Place::line("src/a.rs", 7),
        ),
        fact(
            "crate:a",
            "crate:b",
            FactKind::CargoDependency,
            Place::line("Cargo.toml", 8),
        ),
    ];
    let relations = merge(uses, &parents());
    assert_eq!(
        relations,
        [Relation {
            from: name("crate:a"),
            to: name("crate:b"),
            exact: true,
            found: vec![
                found(FactKind::CargoDependency, Place::line("Cargo.toml", 8)),
                found(FactKind::UseLine, Place::line("src/lib.rs", 4)),
                found(FactKind::Path, Place::line("src/a.rs", 7)),
                found(FactKind::Path, Place::file("src/lib.rs")),
            ],
        }]
    );
}

#[test]
fn exact_is_true_with_a_cargo_dependency_a_go_import_or_a_binding() {
    let at = Place::line("src/lib.rs", 1);
    for (kind, exact) in [
        (FactKind::CargoDependency, true),
        (FactKind::GoImport, true),
        (FactKind::Binding, true),
        (FactKind::UseLine, false),
        (FactKind::Path, false),
    ] {
        let relations = merge(
            vec![fact("crate:a", "crate:b", kind, at.clone())],
            &parents(),
        );
        assert_eq!(relations[0].exact, exact, "{kind}");
    }
}

#[test]
fn the_name_of_a_binding_is_in_its_item_of_found() {
    let at = Place::line("src/lib.rs", 3);
    let mut other = fact("crate:a", "d1:db", FactKind::Binding, at.clone());
    other.name = Some("ARCHIVE".to_owned());
    let uses = vec![
        fact("crate:a", "d1:db", FactKind::Binding, at.clone()),
        other,
    ];
    let relations = merge(uses, &parents());
    let names: Vec<Option<&str>> = relations[0]
        .found
        .iter()
        .map(|item| item.name.as_deref())
        .collect();
    assert_eq!(names, [Some("ARCHIVE"), Some("DB")]);
}

#[test]
fn the_relations_are_sorted_by_from_then_to() {
    let at = Place::line("src/lib.rs", 1);
    let uses = vec![
        fact("module:b::x", "crate:a", FactKind::Path, at.clone()),
        fact("crate:b", "module:a::m", FactKind::Path, at.clone()),
        fact("crate:b", "crate:a", FactKind::Path, at.clone()),
    ];
    let pairs: Vec<(String, String)> = merge(uses, &parents())
        .into_iter()
        .map(|relation| (relation.from.to_string(), relation.to.to_string()))
        .collect();
    assert_eq!(
        pairs,
        [
            ("crate:b".to_owned(), "crate:a".to_owned()),
            ("crate:b".to_owned(), "module:a::m".to_owned()),
            ("module:b::x".to_owned(), "crate:a".to_owned()),
        ]
    );
}

#[test]
fn a_cycle_of_parents_does_not_loop() {
    let mut cycle = parents();
    cycle.insert(name("crate:a"), Some(name("module:a::m::n")));
    let at = Place::line("src/lib.rs", 1);
    let relations = merge(vec![fact("crate:b", "crate:a", FactKind::Path, at)], &cycle);
    assert_eq!(relations.len(), 1);
}
