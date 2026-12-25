use ikarita_model::{
    EntryPoint, Facts, Interface, Page, Place, ReaderId, RouteStart, StepFact, Stop,
};

use super::reach;
use crate::run::ReaderFacts;
use crate::tests::maps::MapMaker;

fn step(from: Stop, to: Stop, sure: bool) -> StepFact {
    StepFact { from, to, sure }
}

/// Two routes; one is in no fact of the reader. The steps have a circle,
/// and a sure and an approximate way to one file.
#[test]
fn a_route_reaches_a_file_by_the_best_way() {
    let entry = |label: &str| EntryPoint {
        interface: Interface::Rest,
        label: label.to_owned(),
        place: Place::file("a.php"),
        pattern: "cakephp-route".to_owned(),
        page: None,
    };
    let map = MapMaker::new()
        .tops(&["crate:a"])
        .with("crate:a", |part| {
            part.entry_points = vec![entry("GET /none"), entry("GET /one")];
        })
        .build();
    let one = Stop::member("a.php", "one");
    let facts = Facts {
        starts: vec![RouteStart {
            owner: map.parts[0].name.clone(),
            label: "GET /one".to_owned(),
            place: Place::file("routes.php"),
            way_in: "routes.php".to_owned(),
            through: vec!["api.php".to_owned()],
            to: Some(one.clone()),
        }],
        steps: vec![
            step(one.clone(), Stop::file("both.php"), false),
            step(one.clone(), Stop::file("page.php"), true),
            step(Stop::file("page.php"), one, true),
            step(Stop::file("page.php"), Stop::file("both.php"), true),
            step(Stop::file("page.php"), Stop::file("perhaps.php"), false),
            step(Stop::member("a.php", "two"), Stop::file("two.php"), true),
        ],
        ..Facts::default()
    };
    let reader = ReaderId::Php;
    let found = reach(&map, &[ReaderFacts { reader, facts }]);
    let rows: Vec<(&str, &[u32], &[u32])> = found
        .files
        .iter()
        .map(|(path, reached)| (path.as_str(), &*reached.sure, &*reached.approximate))
        .collect();
    let expected: [(&str, &[u32], &[u32]); 6] = [
        ("a.php", &[1], &[]),
        ("api.php", &[1], &[]),
        ("both.php", &[1], &[]),
        ("page.php", &[1], &[]),
        ("perhaps.php", &[], &[1]),
        ("routes.php", &[1], &[]),
    ];
    assert_eq!(rows, expected);
}

/// The numbers of the pages come after the ones of the entry points, and a
/// reader with no functions gives no way of one address.
#[test]
fn a_page_is_an_address_with_a_number_after_the_entry_points() {
    let map = MapMaker::new()
        .tops(&["crate:a", "crate:b"])
        .with("crate:a", |part| {
            part.pages = vec![Page {
                label: "/pets".to_owned(),
                place: Place::file("pets.tsx"),
                pattern: "next".to_owned(),
            }];
        })
        .with("crate:b", |part| {
            part.entry_points = vec![EntryPoint {
                interface: Interface::Rest,
                label: "GET /api/pets".to_owned(),
                place: Place::file("api.ts"),
                pattern: "next".to_owned(),
                page: None,
            }];
        })
        .build();
    let page = Stop::member("pets.tsx", "/pets");
    let facts = Facts {
        starts: vec![RouteStart {
            owner: map.parts[0].name.clone(),
            label: "/pets".to_owned(),
            place: Place::file("pets.tsx"),
            through: Vec::new(),
            way_in: "pets.tsx".to_owned(),
            to: Some(page.clone()),
        }],
        steps: vec![step(page, Stop::file("list.tsx"), true)],
        ..Facts::default()
    };
    let reader = ReaderId::Js;
    let found = reach(&map, &[ReaderFacts { reader, facts }]);
    assert_eq!(found.files["pets.tsx"].sure, [1]);
    assert_eq!(found.files["list.tsx"].sure, [1]);
    assert!(found.ways.is_empty());
}
