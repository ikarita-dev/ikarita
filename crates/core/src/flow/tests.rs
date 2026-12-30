//! The picture of a request in an App with no fixed folder names (33c), from
//! a small invented App: a shop with orders, a stock and a helper.

use std::collections::BTreeSet;

use ikarita_model::{
    FactKind, Facts, Map, Output, Place, ReaderId, RouteStart, StepFact, Stop, TableAccess,
    TableFact,
};

mod gaps;
mod helpers;
mod module;
mod one_file;
mod pairs;
mod services;
mod ways;

use super::layout::{HIGHEST, height, sizes};
use super::pairs::Pairs;
use super::texts::for_whom;
use super::{Column, Flow, FlowBox, flows};
use crate::build::CoreMap;
use crate::change::{PartChange, PartChangeKind, made_levels, page_change, view_levels};
use crate::levels::page_home;
use crate::places::checks::problems;
use crate::places::{LevelPlaces, places};
use crate::request::Changed;
use crate::run::ReaderFacts;
use crate::tests::maps::MapMaker;
use crate::tests::name;
use crate::tree::{Reason, TreeFacts};

const FOLDERS: [&str; 7] = [
    "clock", "main", "orders", "report", "routes", "stock", "users",
];

fn map(modules: &[&str]) -> Map {
    let mut maker = MapMaker::new()
        .tops(&["crate:shop"])
        .with("crate:shop", |part| part.code = Place::file("src/main.rs"));
    for module in modules.iter().filter(|module| **module != "main") {
        let own = format!("module:shop::{module}");
        let path = format!("src/{module}.rs");
        maker = maker
            .inside("crate:shop", &[&own])
            .with(&own, |part| part.code = Place::file(&path));
    }
    let uses = [("orders", "clock"), ("stock", "clock"), ("orders", "stock")];
    for (from, to) in uses {
        let (from, to) = (format!("module:shop::{from}"), format!("module:shop::{to}"));
        maker = maker.uses(&from, &to, FactKind::UseLine);
    }
    maker.build()
}

fn step(from: &str, to: Stop) -> StepFact {
    StepFact {
        from: Stop::member(&format!("src/{from}.rs"), "one"),
        to,
        sure: true,
    }
}

fn facts() -> Facts {
    let start = |label: &str, to: &str| RouteStart {
        owner: name("module:shop::routes"),
        label: label.to_owned(),
        place: Place::file("src/routes.rs"),
        way_in: "src/routes.rs".to_owned(),
        through: Vec::new(),
        to: Some(Stop::member(&format!("src/{to}.rs"), "one")),
    };
    Facts {
        can_reach: true,
        starts: vec![
            start("GET /orders", "orders"),
            start("POST /orders", "orders"),
            start("GET /users/{id}", "users"),
        ],
        steps: vec![
            step("orders", Stop::member("src/clock.rs", "one")),
            step("clock", Stop::member("src/stock.rs", "one")),
            // A type of the stock, which reaches no table.
            step("users", Stop::member("src/stock.rs", "small")),
            step("orders", Stop::file("templates/orders/list.html")),
            StepFact {
                from: Stop::file("templates/orders/list.html"),
                to: Stop::file("templates/layout.html"),
                sure: true,
            },
        ],
        tables: vec![TableFact {
            from: Stop::member("src/stock.rs", "one"),
            table: "items".to_owned(),
            access: TableAccess::Read,
            sure: true,
            place: Place::file("src/stock.rs"),
        }],
        ..Facts::default()
    }
}

fn core(modules: &[&str]) -> CoreMap {
    let map = map(modules);
    let mut tree = TreeFacts::default();
    tree.folders.insert(name("crate:shop"), ".".to_owned());
    let files = modules.iter().map(|module| format!("src/{module}.rs"));
    let pages = ["templates/layout.html", "templates/orders/list.html"].map(str::to_owned);
    tree.reasons = files
        .chain(pages)
        .map(|path| (path, Reason::Kind("a file")))
        .collect();
    let all = [ReaderFacts {
        reader: ReaderId::Rust,
        facts: facts(),
    }];
    let flows = flows(&map, &all, &tree);
    CoreMap {
        contents: Vec::new(),
        map,
        tree,
        reach: Default::default(),
        from_files: Vec::new(),
        unread: Vec::new(),
        flows,
        tables: Default::default(),
        tables_made: Vec::new(),
        work: Default::default(),
    }
}

fn own<'a>(flow: &'a Flow, name: &str) -> &'a FlowBox {
    let found = flow.boxes.iter().find(|item| item.name == name);
    found.unwrap_or_else(|| panic!("the box {name}"))
}

#[test]
fn a_request_gives_each_box_its_column() {
    let core = core(&FOLDERS);
    let flow = &core.flows[0];
    let column = |name: &str| own(flow, name).column;
    assert_eq!(column("routes.rs"), Column::WayIn);
    assert_eq!(column("orders.rs"), Column::Answers);
    assert_eq!(column("stock.rs"), Column::Asked);
    // A request passes it, but it asks nothing itself (D832).
    assert_eq!(column("clock.rs"), Column::Helper);
    let small = |name: &str| own(flow, name).small.clone();
    assert_eq!(small("clock.rs"), "2");
    assert_eq!(small("main.rs"), "program");
    assert_eq!(small("report.rs"), "no request");
    // Two methods of one address are one URL.
    assert_eq!(own(flow, "orders.rs").kind, "1 URL");
    assert_eq!(own(flow, "orders.rs").lines, ["/orders", "shows 1 page"]);
    assert_eq!(
        flow.summary,
        "2 URLs in 1 file · a request can reach 1 table · 1 page shown"
    );
}

/// The way from the orders to the stock goes through the helper.
#[test]
fn only_the_ones_that_a_request_brings_there_ask_a_box() {
    let core = core(&FOLDERS);
    let flow = &core.flows[0];
    let stock = own(flow, "stock.rs");
    assert_eq!(stock.aside.as_deref(), Some("for orders.rs"));
    let askers: Vec<&str> = flow
        .asks
        .iter()
        .filter(|(_, to)| *to == stock.part)
        .map(|(from, _)| from.as_str())
        .collect();
    assert_eq!(askers, ["module:shop::orders"]);
}

#[test]
fn the_words_for_are_never_cut() {
    let names = |count: usize| -> BTreeSet<String> {
        (0..count).map(|at| format!("folder{at:02}/")).collect()
    };
    assert_eq!(for_whom(&names(1), 28), "for folder00/");
    assert_eq!(for_whom(&names(2), 28), "for folder00/, folder01/");
    assert_eq!(for_whom(&names(3), 28), "for 3 folders");
    assert_eq!(for_whom(&names(12), 28), "for 12 folders");
    // A name that has no room becomes a number, not a part of a name.
    let long = BTreeSet::from([format!("{}/", "a".repeat(30))]);
    assert_eq!(for_whom(&long, 28), "for 1 folder");
}

fn changed_part(part: &str) -> PartChange {
    PartChange {
        part: name(part),
        change: Some(PartChangeKind::Changed),
        changed_inside: false,
        description_not_updated: false,
        entry_points: Vec::new(),
        pages: Vec::new(),
        files: Vec::new(),
    }
}

fn drawn(now: &CoreMap, before: Option<&CoreMap>) -> LevelPlaces {
    let levels = made_levels(now, before.map(|before| &before.map));
    let level = levels
        .iter()
        .find(|own| own.open == Some(name("crate:shop")));
    places(&level.expect("the level").page_picture(&now.map, "shop"))
}

#[test]
fn the_picture_keeps_the_rules_of_the_places() {
    let placed = drawn(&core(&FOLDERS), None);
    assert_eq!(problems(&placed), Vec::<String>::new());
    let flow = placed.flow.as_ref().expect("a flow");
    let words: Vec<&str> = flow
        .shared
        .iter()
        .map(|line| line.word.text.as_str())
        .collect();
    assert_eq!(words, ["runs", "asks"]);
    assert_eq!(flow.shared[0].arrows.len(), 2);
}

#[test]
fn a_removed_file_is_a_box_only_in_the_view_change() {
    let (now, before) = (core(&FOLDERS[..6]), core(&FOLDERS));
    let gone = name("module:shop::users");
    let placed = drawn(&now, Some(&before));
    let removed = placed.boxes.iter().find(|item| item.part == gone);
    assert!(removed.is_some_and(|item| item.removed && item.change_only));
    let alone = placed.now.as_ref().expect("the places of now");
    assert!(alone.boxes.iter().all(|item| item.part != gone));
    assert_eq!(problems(&placed), Vec::<String>::new());
    // The open folder has no mark: the boxes in it have theirs.
    let change = page_change(&now, &before);
    let levels = change.levels.iter();
    let own = levels.filter(|own| own.open == Some(name("crate:shop")));
    let marks: Vec<&str> = own
        .flat_map(|own| &own.boxes)
        .map(|item| item.part.as_str())
        .collect();
    assert_eq!(marks, [gone.as_str()]);
    assert!(
        view_levels(&now, Some(&before), &[])
            .iter()
            .any(|own| own.flow.is_some())
    );
}

/// A column that is too high loses its last lines, then whole boxes.
#[test]
fn a_high_column_keeps_each_box() {
    let core = core(&FOLDERS);
    let mut item = own(&core.flows[0], "orders.rs").clone();
    item.lines = vec!["a line".to_owned(); 3];
    let count = |sizes: &[Option<usize>], own: Option<usize>| {
        sizes.iter().filter(|size| **size == own).count()
    };
    let few = sizes(&[&item; 4], &Pairs::new(&[&item; 4], 0, false));
    assert_eq!(count(&few, Some(3)), 4);
    let more = sizes(&[&item; 8], &Pairs::new(&[&item; 8], 0, false));
    assert_eq!((count(&more, Some(2)), count(&more, None)), (8, 0));
    let many = sizes(&[&item; 14], &Pairs::new(&[&item; 14], 0, false));
    assert_eq!(many.len(), 14);
    assert!(count(&many, None) > 0);
    let high: i32 = many.iter().map(|own| own.map_or(28, height) + 8).sum();
    assert!(high - 8 <= HIGHEST);
}

/// Level 1 comes first when the repository has another program.
#[test]
fn the_page_starts_in_the_app_when_the_others_are_libraries() {
    let mut core = core(&FOLDERS);
    let mut other = core.map.parts[0].clone();
    other.name = name("crate:text");
    other.outputs = vec![Output::Library];
    core.map.parts.push(other);
    assert_eq!(page_home(&core), Some(name("crate:shop")));
    if let Some(other) = core.map.parts.last_mut() {
        other.outputs = vec![Output::Binary];
    }
    // In the root folder, the App is the repository itself.
    assert_eq!(page_home(&core), Some(name("crate:shop")));
    let folder = "crates/shop".to_owned();
    core.tree.folders.insert(name("crate:shop"), folder);
    assert_eq!(page_home(&core), None);
    if let Some(other) = core.map.parts.last_mut() {
        other.outputs = vec![Output::Library];
    }
    assert_eq!(page_home(&core), Some(name("crate:shop")));
}

/// A line of facts is never cut: the column is as wide as it needs.
#[test]
fn a_column_has_room_for_its_lines() {
    let mut core = core(&FOLDERS);
    let line = "applications, clients, users +2";
    let boxes = &mut core.flows[0].boxes;
    let item = boxes.iter_mut().find(|own| own.column == Column::Asked);
    item.expect("a box that is asked").lines = vec![line.to_owned()];
    let placed = drawn(&core, None);
    let is_it = |own: &&crate::places::BoxPlace| own.text.as_deref() == Some(line);
    let width = placed.boxes.iter().find(is_it).expect("the box").width;
    assert!(width.value() >= 22.0 + 6.8 * 31.0);
}
