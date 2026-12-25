use ikarita_model::{EntryPoint, Facts, Interface, Place, ReaderId, RouteStart, StepFact, Stop};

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
