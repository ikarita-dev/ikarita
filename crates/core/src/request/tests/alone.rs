//! The services and the stores with no call that a reader found (33a,
//! D898), and the engine that an App mounts (D899).

use ikarita_model::{EntryPoint, FactKind, Interface, Map, Output, Part, Role, Station};

use super::super::data::{Tables, with_data};
use super::changed::core;
use super::maps::{cake, uses};
use super::{level, placed};
use crate::levels::page_home;
use crate::places::checks::problems;
use crate::tests::name;

const APP: &str = "php-app:.";

/// The shop with 200 folders, and a service that `from` uses.
fn with_service(from: &str, fact: FactKind) -> Map {
    let mut map = cake(200);
    let mut service = map.parts[0].clone();
    service.name = name("service:mail");
    service.role = Role::Outside;
    service.parent = None;
    service.stations.clear();
    service.facts.clear();
    map.parts.push(service);
    let mut relation = uses(from, "service:mail", fact, Some("mail"));
    if from == APP {
        relation.found[0].place.path = "composer.json".to_owned();
    }
    map.relations.push(relation);
    map.sort();
    map
}

#[test]
fn a_service_with_only_a_package_has_a_box_that_names_the_file() {
    let map = with_service(APP, FactKind::Package);
    let own = with_data(vec![level(&map, None)], &map, &Tables::new()).remove(0);
    let service = name("service:mail");
    assert!(own.boxes.iter().any(|item| item.part == service));
    assert!(own.lines.iter().all(|line| line.to != service));
    assert_eq!(own.facts.outside, level(&cake(200), None).facts.outside + 1);
    let notes = &own.request.as_ref().expect("a request").notes;
    assert_eq!(notes[&service], "package in composer.json");
    assert_eq!(problems(&placed(&map, None)), Vec::<String>::new());
}

#[test]
fn a_service_whose_caller_is_not_drawn_has_a_line_from_the_frame() {
    // A folder under `+N more` has the line of its frame.
    let map = with_service("php-folder:src/Folder150", FactKind::Address);
    let own = level(&map, None);
    let service = name("service:mail");
    assert!(own.lines.iter().any(|line| line.to == service));
    assert_eq!(problems(&placed(&map, None)), Vec::<String>::new());
}

#[test]
fn a_service_that_went_away_has_its_box_in_the_comparison() {
    let before = with_service(APP, FactKind::Package);
    let own = level(&cake(200), Some(&before));
    let mail = own
        .boxes
        .iter()
        .find(|item| item.part == name("service:mail"));
    assert!(mail.is_some_and(|item| item.removed));
}

#[test]
fn an_engine_that_the_app_mounts_does_not_stop_the_first_picture() {
    let mut map = cake(1);
    let mut engine = map
        .parts
        .iter()
        .find(|part| part.name == name(APP))
        .expect("the App")
        .clone();
    engine.name = name("php-app:gems/members");
    engine.code.path = "gems/members/composer.json".to_owned();
    let answers = map.parts.iter();
    let mut answers = answers.filter(|part| part.stations.contains(&Station::Answer));
    let mut routes = answers.next().expect("the controllers").clone();
    routes.stations.push(Station::WayIn);
    routes.name = name("php-folder:gems/members/app");
    // As many addresses as the App: none has more than half (D909).
    let all = map.parts.iter().flat_map(|part| part.entry_points.clone());
    routes.entry_points = all.collect();
    routes.parent = Some(engine.name.clone());
    map.parts.extend([engine, routes]);
    map.sort();
    let mut core = core(map, &[]);
    let folders = &mut core.tree.folders;
    folders.insert(name(APP), ".".to_owned());
    folders.insert(name("php-app:gems/members"), "gems/members".to_owned());
    // Two Apps that answer, and no relation: the person chooses.
    assert_eq!(page_home(&core), None);
    // A call from one to the other is not a mount.
    let to = |fact| uses(APP, "php-app:gems/members", fact, None);
    core.map.relations.push(to(FactKind::Address));
    assert_eq!(page_home(&core), None);
    core.map.relations.push(to(FactKind::PackageDependency));
    assert_eq!(page_home(&core), Some(name(APP)));
    core.map.relations.truncate(core.map.relations.len() - 2);
    let own = core.map.parts.iter_mut();
    for part in own.filter(|part| part.name == name("php-app:gems/members")) {
        part.outputs = vec![Output::Library];
    }
    assert_eq!(page_home(&core), Some(name(APP)));
}

/// A second App in `cli/` with a small local server: a command line program.
fn with_program(root: usize, program: usize) -> crate::build::CoreMap {
    let mut map = cake(1);
    let place = map.parts[0].code.clone();
    let routes = |start: &str, number: usize| -> Vec<EntryPoint> {
        let entry = |at: usize| EntryPoint {
            interface: Interface::Rest,
            label: format!("GET /{start}{at}"),
            pattern: "test".to_owned(),
            place: place.clone(),
            page: None,
        };
        (0..number).map(entry).collect()
    };
    let is_app = |part: &&Part| part.name == name(APP);
    let mut cli = map.parts.iter().find(is_app).expect("the App").clone();
    cli.name = name("go-module:cli");
    cli.code.path = "cli/go.mod".to_owned();
    for part in &mut map.parts {
        part.entry_points.clear();
    }
    let is_answer = |part: &&mut Part| part.stations.contains(&Station::Answer);
    let answers = map.parts.iter_mut().find(is_answer);
    let answers = answers.expect("the controllers");
    answers.entry_points = routes("orders", root);
    let mut server = answers.clone();
    server.stations.push(Station::WayIn);
    server.name = name("go-package:cli/server");
    server.parent = Some(cli.name.clone());
    server.entry_points = routes("local", program);
    map.parts.extend([cli, server]);
    map.sort();
    let mut core = core(map, &[]);
    let folders = &mut core.tree.folders;
    folders.insert(name(APP), ".".to_owned());
    folders.insert(name("go-module:cli"), "cli".to_owned());
    core
}

#[test]
fn a_small_server_of_a_program_does_not_stop_the_first_picture() {
    assert_eq!(page_home(&with_program(9, 3)), Some(name(APP)));
    // Half of the addresses is not more than half: the person chooses.
    assert_eq!(page_home(&with_program(3, 3)), None);
    assert_eq!(page_home(&with_program(2, 9)), None);
    // Only the App in the root folder can be the first picture this way.
    let mut core = with_program(9, 3);
    let folders = &mut core.tree.folders;
    folders.insert(name(APP), "web".to_owned());
    assert_eq!(page_home(&core), None);
}
