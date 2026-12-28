//! A folder with more files than rows (33i): the files that say the most, the
//! tables of all its files, and a change behind `+N more`.

use std::collections::BTreeMap;

use ikarita_model::{FactKind, Map};

use super::changed::core;
use super::maps::{made, uses};
use super::next::{file, next};
use crate::build::CoreMap;
use crate::change::{made_levels, view_levels};
use crate::levels::Level;
use crate::places::checks::problems;
use crate::places::{LevelPlaces, places};
use crate::request::work::Access;
use crate::tests::name;

const LIB: &str = "js-folder:lib";

/// An App whose `lib/` has 30 files. File 20 asks nine tables, file 25 asks
/// one, and the page uses file 7.
fn app() -> Map {
    let map = next(1);
    let mut folder = map
        .parts
        .iter()
        .find(|part| part.name == name("js-folder:db"));
    let mut folder = folder.take().expect("the folder").clone();
    folder.name = name(LIB);
    folder.label = "lib".to_owned();
    folder.code = ikarita_model::Place::file("lib");
    folder.stations.clear();
    let (mut parts, mut relations) = (map.parts, map.relations);
    parts.push(folder);
    parts.extend((0..30).map(|at| file(&format!("lib/h{at:02}.ts"))));
    for at in [20, 25] {
        let from = format!("js-file:lib/h{at}.ts");
        relations.push(uses(&from, "database:postgresql", FactKind::Package, None));
    }
    relations.push(uses(
        "js-file:app/page.tsx",
        "js-file:lib/h07.ts",
        FactKind::Import,
        None,
    ));
    made(parts, relations)
}

fn with_tables(changed: &[String]) -> CoreMap {
    let mut core = core(app(), changed);
    let access = |writes| Access {
        reads: true,
        writes,
    };
    let many = (0..9).map(|at| (format!("t{at}"), access(false)));
    let asked = &mut core.work.asked;
    asked.insert("lib/h20.ts".to_owned(), many.collect());
    let one = BTreeMap::from([("orders".to_owned(), access(true))]);
    asked.insert("lib/h25.ts".to_owned(), one);
    core.work.counts.insert(name("js-app:."), 12);
    core
}

fn lib(levels: Vec<Level>) -> Level {
    let mut levels = levels.into_iter();
    levels
        .find(|level| level.open == Some(name(LIB)))
        .expect("the level of the folder")
}

/// The names and the words of the rows of the folder, from the top.
fn rows(drawn: &LevelPlaces) -> Vec<(&str, Option<&str>)> {
    let boxes = drawn.boxes.iter();
    let own = boxes.filter_map(|item| {
        let path = item.part.as_str().strip_prefix("js-file:lib/")?;
        Some((item.y, path, item.text.as_deref()))
    });
    let mut own: Vec<_> = own.collect();
    own.sort_unstable();
    own.into_iter()
        .map(|(_, path, text)| (path, text))
        .collect()
}

fn more(drawn: &LevelPlaces) -> &str {
    let row = drawn.rows.iter().find(|row| row.more);
    &row.expect("the last row").text
}

#[test]
fn the_files_that_ask_the_most_are_first_and_no_row_with_a_word_is_after_one_without() {
    let core = with_tables(&[]);
    let level = lib(made_levels(&core, None));
    let drawn = places(&level.page_picture(&core.map, "desk"));
    assert_eq!(problems(&drawn), Vec::<String>::new());
    let rows = rows(&drawn);
    assert_eq!(rows.len(), 12);
    assert_eq!(rows[0], ("h20.ts", Some("reads 9 tables")));
    assert_eq!(rows[1], ("h25.ts", Some("reads and writes orders")));
    assert_eq!(rows[2], ("h07.ts", Some("1 file uses it")));
    assert!(rows[3..].iter().all(|(_, text)| text.is_none()));
    assert_eq!(more(&drawn), "+18 more");
    // The picture with each file, for the click on the last row.
    let full = level.in_full.as_deref().expect("a full picture");
    let full = places(&full.page_picture(&core.map, "desk"));
    assert_eq!(problems(&full), Vec::<String>::new());
    assert_eq!(self::rows(&full).len(), 30);
    assert!(full.rows.iter().all(|row| !row.more));
    // Its rows are in columns, and the ones of the short picture stay.
    let at = |drawn: &LevelPlaces| -> BTreeMap<_, _> {
        let boxes = drawn.boxes.iter();
        let own = boxes.filter(|item| item.part.as_str().starts_with("js-file:lib/"));
        own.map(|item| (item.part.clone(), (item.x, item.y)))
            .collect()
    };
    let (short, full) = (at(&drawn), at(&full));
    assert!(short.iter().all(|(part, place)| full[part] == *place));
    let columns: std::collections::BTreeSet<_> = full.values().map(|(x, _)| *x).collect();
    assert!(columns.len() > 1);
}

#[test]
fn the_database_counts_the_tables_of_each_file_and_the_card_has_all() {
    let core = with_tables(&[]);
    let level = lib(made_levels(&core, None));
    let drawn = places(&level.page_picture(&core.map, "desk"));
    let part = name("database:postgresql");
    let store = drawn.boxes.iter().find(|item| item.part == part);
    let store = store.expect("the database");
    let text: Vec<&str> = store.text.as_deref().unwrap_or("").lines().collect();
    assert_eq!(text.len(), 10);
    assert_eq!((text[0], text[9]), ("10 of 12 tables", "+2 more"));
    let all: Vec<&str> = store.aside.as_deref().unwrap_or("").lines().collect();
    assert_eq!(all.len(), 10);
    assert_eq!(all[0], "orders · read and written");
}

#[test]
fn a_changed_file_behind_the_last_row_has_a_row_or_a_count_in_the_view_change() {
    let of = |changed: &[usize]| {
        let changed = changed.iter().map(|at| format!("js-file:lib/h{at:02}.ts"));
        let changed: Vec<String> = changed.collect();
        let (now, before) = (with_tables(&changed), with_tables(&[]));
        let level = lib(view_levels(&now, Some(&before), &[]));
        let picture = |level: &Level| places(&level.page_picture(&now.map, "desk"));
        (picture(&level), level.in_change.as_deref().map(picture))
    };
    let (first, change) = of(&[29]);
    let change = change.expect("a picture for the view Change");
    assert_eq!(problems(&change), Vec::<String>::new());
    assert!(!rows(&first).iter().any(|(path, _)| *path == "h29.ts"));
    assert!(rows(&change).iter().any(|(path, _)| *path == "h29.ts"));
    assert_eq!(more(&change), "+18 more");
    // More changed files than rows.
    let (_, change) = of(&(5..25).collect::<Vec<_>>());
    assert_eq!(more(&change.expect("a picture")), "+18 more, 8 changed");
    // A change that shows already needs no second picture.
    assert!(of(&[20]).1.is_none());
}
