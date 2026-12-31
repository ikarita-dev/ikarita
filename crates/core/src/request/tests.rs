//! The picture of a request on made maps: the shape of a CakePHP app and of
//! a Laravel app, with 1, 12 and 200 items in a folder.

use ikarita_model::{FactName, Map, Station};

use crate::levels::{Level, page_levels};
use crate::places::checks::problems;
use crate::places::{LevelPlaces, places};
use crate::tests::name;

use super::Look;

mod alone;
mod beside;
mod cake;
mod cake_model;
mod changed;
mod full;
mod inside;
mod libraries;
mod maps;
mod next;
mod rails;
mod stacks;
mod tops;
mod urls;
mod words;
mod work;

use maps::{cake, laravel};

fn level(map: &Map, before: Option<&Map>) -> Level {
    page_levels(map, before)
        .into_iter()
        .find(|level| level.open == Some(name("php-app:.")))
        .expect("the level of the App")
}

fn placed(map: &Map, before: Option<&Map>) -> LevelPlaces {
    let picture = level(map, before).page_picture(map, "shop");
    places(&picture)
}

fn look(placed: &LevelPlaces, part: &str) -> Option<Look> {
    let found = placed.boxes.iter().find(|item| item.part == name(part));
    found.and_then(|item| item.look)
}

#[test]
fn the_picture_keeps_each_rule_for_1_12_and_200_items() {
    for count in [1, 12, 200] {
        for map in [cake(count), laravel(count)] {
            map.check().expect("map data");
            let first = placed(&map, None);
            assert_eq!(problems(&first), Vec::<String>::new(), "{count} items");
            assert_eq!(first, placed(&map, None), "the same map, the same picture");
        }
    }
}

#[test]
fn the_folders_of_the_stations_are_open_and_the_others_closed() {
    let drawn = placed(&cake(1), None);
    for (part, expected) in [
        ("config-folder:config", Look::Frame),
        ("route-file:config/routes.php", Look::Large),
        ("php-folder:src", Look::Frame),
        ("php-folder:src/Controller", Look::Large),
        ("php-folder:src/Folder000", Look::Small),
        ("template-folder:templates", Look::Frame),
        ("static-folder:webroot", Look::Large),
    ] {
        assert_eq!(look(&drawn, part), Some(expected), "{part}");
    }
    let rows: Vec<(&str, Option<&str>)> = drawn
        .rows
        .iter()
        .map(|row| (row.text.as_str(), row.note.as_deref()))
        .collect();
    assert_eq!(
        rows,
        [
            ("schema/", None),
            ("app.php", Some("chooses MySQL")),
            ("paths.php", None)
        ]
    );
}

#[test]
fn the_lines_of_the_request_have_their_words() {
    let drawn = placed(&cake(1), None);
    let word = |from: &str, to: &str| {
        let line = drawn
            .lines
            .iter()
            .find(|l| l.from == name(from) && l.to == name(to));
        let line = line.unwrap_or_else(|| panic!("a line {from} -> {to}"));
        (line.word.as_ref().map(|word| word.text.clone()), line.quiet)
    };
    let shown = |text: &str| (Some(text.to_owned()), false);
    let (controller, model) = ("php-folder:src/Controller", "php-folder:src/Model");
    assert_eq!(
        word("route-file:config/routes.php", controller),
        shown("runs")
    );
    assert_eq!(word(controller, model), shown("asks"));
    assert_eq!(word(model, controller), (None, false));
    assert_eq!(
        word(controller, "template-folder:templates"),
        shown("shows")
    );
    assert_eq!(
        word("template-folder:templates", "static-folder:webroot"),
        shown("loads scripts")
    );
    assert_eq!(word(model, "database:mysql"), shown("reads and writes"));
    let mails = word("php-folder:src/Mailer", "template-folder:templates/email");
    assert_eq!(mails, shown("sends e-mails"));
    // The settings and the small boxes show their lines when selected.
    assert_eq!(
        word("php-folder:src/Folder000", "config-folder:config"),
        (None, true)
    );
    assert_eq!(word(controller, "php-folder:src/Folder000"), (None, true));
}

#[test]
fn a_large_folder_says_how_many_items_it_does_not_draw() {
    let drawn = placed(&laravel(200), None);
    let more: Vec<&str> = drawn
        .rows
        .iter()
        .filter(|row| row.more && row.part == name("php-folder:app"))
        .map(|row| row.text.as_str())
        .collect();
    let small = drawn
        .boxes
        .iter()
        .filter(|item| item.part.as_str().starts_with("php-folder:app/Folder"))
        .count();
    assert_eq!(more, [format!("+{} more", 200 - small)]);
    assert!((1..=12).contains(&small));
    // 80 % of a stage of 1168 × 745 in a window of 1440 × 900.
    assert!(
        drawn.width <= 1460 && drawn.height <= 940,
        "{} × {}",
        drawn.width,
        drawn.height
    );
}

#[test]
fn a_removed_folder_is_in_its_frame_in_the_change_view_only() {
    let (now, before) = (cake(1), cake(3));
    let drawn = placed(&now, Some(&before));
    assert_eq!(problems(&drawn), Vec::<String>::new());
    let gone = "php-folder:src/Folder002";
    let found = drawn.boxes.iter().find(|item| item.part == name(gone));
    assert!(found.is_some_and(|item| item.removed && item.change_only));
    let of_now = drawn.now.as_ref().expect("the places of now");
    assert_eq!(look(of_now, gone), None);
    assert_eq!(of_now.lines.len(), drawn.lines.len());
}

#[test]
fn an_app_with_no_way_in_keeps_its_picture() {
    let mut map = cake(1);
    for part in &mut map.parts {
        part.stations.retain(|station| *station != Station::WayIn);
        part.facts.retain(|fact| fact.name != FactName::Urls);
    }
    let level = level(&map, None);
    assert_eq!(level.request, None);
    assert_eq!(level.boxes.len(), 5);
}
