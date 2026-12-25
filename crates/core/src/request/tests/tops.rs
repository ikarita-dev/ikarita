//! The boxes of the top folders with no station (33a, D759), and the lines
//! that a person must not look for.

use ikarita_model::{Fact, FactKind, FactName, Map, Role};

use super::maps::{cake, uses};
use super::{level, placed};
use crate::places::checks::problems;
use crate::places::{LevelPlaces, places};
use crate::tests::name;
use crate::tree::TopFolder;

/// The picture of the App with this number of other top folders.
fn with_tops(map: &Map, count: usize, has_request: bool) -> LevelPlaces {
    let mut picture = level(map, None).page_picture(map, "shop");
    if !has_request {
        assert!(picture.request.is_none());
    }
    picture.quiet = (0..count)
        .map(|number| TopFolder {
            path: format!("folder{number:02}"),
            name: format!("folder{number:02}/"),
            text: "test code".to_owned(),
            is_counted: false,
            part: None,
        })
        .collect();
    places(&picture)
}

fn no_request() -> Map {
    let mut map = cake(1);
    for part in &mut map.parts {
        part.stations.clear();
        part.facts.retain(|fact| fact.name != FactName::Urls);
    }
    map
}

#[test]
fn each_top_folder_has_its_box_for_3_12_and_40_folders() {
    for (map, has_request) in [(cake(12), true), (no_request(), false)] {
        for count in [3, 12, 40] {
            let drawn = with_tops(&map, count, has_request);
            assert_eq!(problems(&drawn), Vec::<String>::new(), "{count} folders");
            let quiet = drawn.quiet.as_ref().expect("the quiet boxes");
            let paths: Vec<&str> = quiet.boxes.iter().map(|b| b.path.as_str()).collect();
            let expected: Vec<String> = (0..count).map(|n| format!("folder{n:02}")).collect();
            assert_eq!(paths, expected, "the order of the list");
            // The words stay readable: 70 % of a stage of 1168 × 745.
            assert!(
                count > 12 || (drawn.width <= 1668 && drawn.height <= 1064),
                "{count} folders: {} × {}",
                drawn.width,
                drawn.height
            );
        }
    }
}

#[test]
fn a_folder_with_no_reason_says_how_much_is_in_it() {
    let map = cake(1);
    let mut picture = level(&map, None).page_picture(&map, "shop");
    picture.quiet = vec![TopFolder {
        path: "docs".to_owned(),
        name: "docs/".to_owned(),
        text: "152 files".to_owned(),
        is_counted: true,
        part: None,
    }];
    let drawn = places(&picture);
    let quiet = drawn.quiet.expect("the quiet box");
    assert_eq!(quiet.boxes[0].inside.as_deref(), Some("152 files"));
}

/// D871: the first word when two have no room; the list has both.
#[test]
fn a_long_reason_is_never_cut() {
    let map = no_request();
    let words = |names: [&str; 2]| {
        let mut picture = level(&map, None).page_picture(&map, "shop");
        let texts = ["settings, documents", "part of the Go module"];
        let made = names.iter().zip(texts).map(|(name, text)| TopFolder {
            path: (*name).to_owned(),
            name: format!("{name}/"),
            text: text.to_owned(),
            is_counted: text.starts_with("part"),
            part: None,
        });
        // The words of the module need a wide box.
        picture.quiet = made.take(if names[1].is_empty() { 1 } else { 2 }).collect();
        let boxes = places(&picture).quiet.expect("the quiet boxes").boxes;
        let words = boxes.into_iter().map(|own| own.inside);
        words.collect::<Vec<Option<String>>>()
    };
    assert_eq!(words(["contrib", ""]), [Some("settings".to_owned())]);
    let wide = words(["contrib", "etc"]);
    assert_eq!(wide, [None, Some("part of the Go module".to_owned())]);
}

/// The map with this number of schedules in the file of the routes.
fn with_jobs(count: usize) -> Map {
    let mut map = cake(1);
    let store = map.parts.iter().find(|p| p.role == Role::Data);
    let store = store.expect("the database").clone();
    for number in 0..count {
        let job = format!("job:clean-{number}");
        let mut part = store.clone();
        part.name = name(&job);
        part.role = Role::Job;
        part.label = format!("clean-{number}");
        part.facts = vec![Fact {
            name: FactName::Schedule,
            value: "0 0 * * *".to_owned(),
        }];
        map.parts.push(part);
        let to = "php-folder:src/Controller";
        map.relations
            .push(uses(&job, to, FactKind::Runs, Some("clean")));
    }
    map.sort();
    map
}

#[test]
fn the_lines_of_many_jobs_do_not_hide_the_path_of_the_request() {
    for (count, is_quiet) in [(3, false), (4, true)] {
        let drawn = placed(&with_jobs(count), None);
        let jobs: Vec<bool> = drawn
            .lines
            .iter()
            .filter(|line| line.from.as_str().starts_with("job:"))
            .map(|line| line.quiet)
            .collect();
        assert_eq!(jobs, vec![is_quiet; count]);
    }
}

#[test]
fn a_folder_that_calls_a_service_stays_in_a_full_frame() {
    let mut map = cake(200);
    let mut service = map.parts[0].clone();
    service.name = name("service:mail");
    service.role = Role::Outside;
    service.parent = None;
    service.stations.clear();
    map.parts.push(service);
    let caller = "php-folder:src/Folder150";
    map.relations.push(uses(
        caller,
        "service:mail",
        FactKind::Package,
        Some("mail"),
    ));
    map.sort();
    let drawn = placed(&map, None);
    assert_eq!(problems(&drawn), Vec::<String>::new());
    let has = |part: &str| drawn.boxes.iter().any(|item| item.part == name(part));
    assert!(has(caller) && has("service:mail"));
    assert!(!has("php-folder:src/Folder149"));
}
