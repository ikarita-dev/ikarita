use ikarita_model::{
    AskFact, EntryPoint, FactKind, Facts, FunctionLines, GapFact, ImportUse, Interface, OpenQuery,
    Place, ReaderId, Role, RouteStart, StepFact, Stop, TableAccess, TableFact, WayLimits,
};

use crate::reach::{Reach, WayUse, reach};
use crate::run::ReaderFacts;
use crate::tests::maps::MapMaker;

mod asks;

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
/// around `help` has the function `hook`, which no route runs. `change` can
/// change the facts of the reader.
fn example_with(change: impl FnOnce(&mut Facts)) -> (ikarita_model::Map, Reach) {
    let entry = |label: &str| EntryPoint {
        interface: Interface::Rest,
        label: label.to_owned(),
        place: Place::file("a.php"),
        pattern: "cakephp-route".to_owned(),
        page: None,
    };
    let mut map = MapMaker::new()
        .tops(&["crate:a", "r2:mail"])
        .uses("crate:a", "r2:mail", FactKind::Binding)
        .with("crate:a", |part| {
            part.entry_points = vec![entry("GET /none"), entry("GET /one"), entry("GET /two")];
        })
        .build();
    map.parts[1].role = Role::Outside;
    // An import: outside all functions.
    map.relations[0].found[0].place = at("c.php", 2);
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
    let mut facts = Facts {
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
        way_limits: Some(WayLimits::default()),
        ..Facts::default()
    };
    change(&mut facts);
    let reader = ReaderId::Php;
    let found = reach(&map, &[ReaderFacts { reader, facts }]);
    (map, found)
}

fn example() -> (ikarita_model::Map, Reach) {
    example_with(|_| ())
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
                    WayUse::Shows(name) => format!("shows {name}"),
                    WayUse::Asks(number) => format!("asks {number}"),
                    WayUse::Through(_, name) => format!("through {name}"),
                    WayUse::Gap(_, text) => format!("gap {text}"),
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

/// A query in a constant is on a line outside all functions. It was lost with
/// no word: the card of the address had neither its table nor a gap.
#[test]
fn a_query_outside_all_functions_belongs_to_the_function_that_names_it() {
    let (_, reach) = example_with(|facts| {
        for table in &mut facts.tables {
            table.place.line = Some(90);
        }
        for open in &mut facts.open_queries {
            open.place.line = Some(90);
        }
    });
    let mut rows = Vec::new();
    for file in reach.ways.values() {
        for ((first, name), own) in &file.functions {
            for (line, what) in own.uses.keys() {
                assert_eq!(line, first, "{name}");
                rows.push(format!("{name} {what:?}"));
            }
        }
    }
    assert!(
        rows.contains(&"A::one Writes(\"loans\")".to_owned()),
        "{rows:?}"
    );
    assert!(rows.contains(&"A::two Open".to_owned()), "{rows:?}");
    assert!(
        rows.contains(&"B::help Reads(\"books\")".to_owned()),
        "{rows:?}"
    );
}

#[test]
fn the_map_follows_only_an_address_that_a_reader_followed() {
    let (map, reach) = example();
    assert!(reach.follows(&map, "GET /one"));
    assert!(!reach.follows(&map, "GET /none"));
    assert!(!reach.follows(&map, "GET /three"));
}

#[test]
fn a_reader_with_no_limits_has_no_ways() {
    let (map, reach) = example_with(|facts| facts.way_limits = None);
    assert!(reach.ways.is_empty());
    assert!(reach.way_limits.is_empty());
    assert!(!reach.follows(&map, "GET /one"));
    assert!(reach.files.contains_key("b.php"));
}

#[test]
fn code_that_can_run_shows_its_page_and_perhaps_uses_the_service_of_its_file() {
    let (_, reach) = example_with(|facts| {
        facts.can_reach = true;
        let one = facts.functions[0].at.clone();
        let to = Stop::file("pages/one.html");
        facts.steps.push(StepFact {
            from: one,
            to,
            sure: true,
        });
    });
    let one = &reach.ways["a.php"].functions[&(10, "A::one".to_owned())];
    let page = (10, WayUse::Shows("pages/one.html".to_owned()));
    assert_eq!(one.uses[&page].sure, [1]);
    // Only `GET /one` runs code of the file with the import.
    let import = &reach.ways["c.php"].functions[&(2, String::new())];
    let own: Vec<_> = import.uses.values().collect();
    assert_eq!(own.len(), 1);
    assert!(own[0].sure.is_empty());
    assert_eq!(own[0].approximate, [1]);
}
