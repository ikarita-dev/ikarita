use ikarita_model::{
    EntryPoint, Facts, FunctionLines, Interface, OpenQuery, Place, ReaderId, RouteStart, StepFact,
    Stop, TableAccess, TableFact,
};

use crate::reach::{Reach, WayUse, reach};
use crate::run::ReaderFacts;
use crate::tests::maps::MapMaker;

fn at(path: &str, line: u32) -> Place {
    Place {
        path: path.to_owned(),
        line: Some(line),
    }
}

fn function(at: &Stop, name: &str, first: u32, last: u32) -> FunctionLines {
    FunctionLines {
        at: at.clone(),
        name: name.to_owned(),
        first,
        last,
    }
}

fn table(from: &Stop, name: &str, access: TableAccess, place: Place) -> TableFact {
    TableFact {
        from: from.clone(),
        table: name.to_owned(),
        access,
        sure: true,
        place,
    }
}

/// Two routes. `one` runs `help` for sure and `base` perhaps; the class
/// around `help` has the function `hook`, which no route runs.
fn example() -> (ikarita_model::Map, Reach) {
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
            part.entry_points = vec![entry("GET /none"), entry("GET /one"), entry("GET /two")];
        })
        .build();
    let one = Stop::member("a.php", "one");
    let two = Stop::member("a.php", "two");
    let help = Stop::member("b.php", "help");
    let body = Stop::member("b.php", "");
    let hook = Stop::member("b.php", "hook");
    let base = Stop::member("c.php", "base");
    let start = |label: &str, line: u32, to: &Stop| RouteStart {
        owner: map.parts[0].name.clone(),
        label: label.to_owned(),
        place: at("routes.php", line),
        way_in: "routes.php".to_owned(),
        through: Vec::new(),
        to: Some(to.clone()),
    };
    let step = |from: &Stop, to: &Stop, sure: bool| StepFact {
        from: from.clone(),
        to: to.clone(),
        sure,
    };
    let (read, write) = (TableAccess::Read, TableAccess::Write);
    let facts = Facts {
        starts: vec![start("GET /one", 3, &one), start("GET /two", 4, &two)],
        steps: vec![
            step(&one, &help, true),
            step(&one, &base, false),
            step(&two, &help, true),
            step(&help, &body, true),
            step(&body, &hook, true),
        ],
        tables: vec![
            table(&one, "loans", write, at("a.php", 12)),
            // The place is in the class above.
            table(&two, "rooms", read, at("c.php", 6)),
            table(&help, "books", read, at("b.php", 6)),
            table(&hook, "members", read, at("b.php", 9)),
            table(&base, "books", read, at("c.php", 5)),
        ],
        open_queries: vec![OpenQuery {
            from: two.clone(),
            place: at("a.php", 22),
        }],
        functions: vec![
            function(&one, "A::one", 10, 15),
            function(&two, "A::two", 20, 25),
            function(&help, "B::help", 5, 7),
            function(&hook, "B::hook", 8, 10),
            function(&base, "C::base", 4, 7),
        ],
        ..Facts::default()
    };
    let reader = ReaderId::Php;
    let found = reach(&map, &[ReaderFacts { reader, facts }]);
    (map, found)
}

#[test]
fn an_address_has_its_line_its_function_and_the_uses_of_the_code_that_it_runs() {
    let (_, reach) = example();
    let routes = &reach.ways["routes.php"].routes;
    assert_eq!(Vec::from_iter(routes.clone()), [(3, vec![1]), (4, vec![2])]);
    let mut rows = Vec::new();
    for file in reach.ways.values() {
        for ((line, name), own) in &file.functions {
            rows.push(format!("{line} {name} answers {:?}", own.answers));
            for ((line, what), own) in &own.uses {
                let what = match what {
                    WayUse::Reads(name) => format!("reads {name}"),
                    WayUse::Writes(name) => format!("writes {name}"),
                    WayUse::Open => "open".to_owned(),
                    WayUse::Calls(name) => format!("calls {name}"),
                };
                rows.push(format!(
                    "  {line} {what} {:?} {:?}",
                    own.sure, own.approximate
                ));
            }
        }
    }
    // No `B::hook`: the class does not run it.
    let expected = [
        "10 A::one answers [1]",
        "  12 writes loans [1] []",
        "20 A::two answers [2]",
        "  22 open [2] []",
        "5 B::help answers []",
        "  6 reads books [1, 2] []",
        "4 C::base answers []",
        "  5 reads books [] [1]",
        "  6 reads rooms [2] []",
    ];
    assert_eq!(rows, expected);
}

#[test]
fn the_map_follows_only_an_address_that_a_reader_followed() {
    let (map, reach) = example();
    assert!(reach.follows(&map, "GET /one"));
    assert!(!reach.follows(&map, "GET /none"));
    assert!(!reach.follows(&map, "GET /three"));
}
