//! The picture of the view Change of an App with full frames (33a): a
//! changed folder that `+N more` hides takes the place of another one.

use std::collections::BTreeMap;

use ikarita_model::{Map, StableName};

use crate::build::CoreMap;
use crate::change::{page_change, view_levels};
use crate::content::{FileHash, PartContent};
use crate::levels::Level;
use crate::places::checks::problems;
use crate::places::{LevelPlaces, places};
use crate::tests::name;

use super::maps::laravel;

/// The map, with another content of the parts of `changed`.
pub(super) fn core(map: Map, changed: &[String]) -> CoreMap {
    let contents = map.parts.iter().filter(|part| part.role.is_code());
    let contents = contents.map(|part| PartContent {
        part: part.name.clone(),
        files: vec![FileHash {
            path: part.code.path.clone(),
            sha256: changed.contains(&part.name.to_string()).to_string(),
        }],
        span: None,
    });
    CoreMap {
        contents: contents.collect(),
        map,
        tree: Default::default(),
        reach: Default::default(),
        from_files: Vec::new(),
        unread: Vec::new(),
        flows: Vec::new(),
        tables: Default::default(),
        tables_made: Vec::new(),
        work: Default::default(),
    }
}

fn folder(number: usize) -> String {
    format!("php-folder:app/Folder{number:03}")
}

/// The level of the App with a change of these folders, and its places.
fn drawn(changed: &[usize]) -> (Level, LevelPlaces, Option<LevelPlaces>) {
    let changed: Vec<String> = changed.iter().map(|at| folder(*at)).collect();
    let (now, before) = (core(laravel(200), &changed), core(laravel(200), &[]));
    let mut all = view_levels(&now, Some(&before), &[]).into_iter();
    let level = all.find(|level| level.open == Some(name("php-app:.")));
    let level = level.expect("the level of the App");
    let picture = |level: &Level| places(&level.page_picture(&now.map, "shop"));
    let in_change = level.in_change.as_deref().map(picture);
    // The marks are of the boxes that the view Change draws.
    let marks = page_change(&now, &before);
    let marks = marks.levels.iter().find(|item| item.open == level.open);
    let marked = &marks.expect("the marks").boxes;
    let boxes = &level.in_change.as_deref().unwrap_or(&level).boxes;
    for part in changed.iter().map(|part| name(part)) {
        let has_box = boxes.iter().any(|item| item.part == part);
        assert_eq!(marked.iter().any(|item| item.part == part), has_box);
    }
    (level.clone(), picture(&level), in_change)
}

fn at(placed: &LevelPlaces) -> BTreeMap<StableName, (String, String)> {
    let place = |x: &dyn ToString, y: &dyn ToString| (x.to_string(), y.to_string());
    let boxes = placed.boxes.iter();
    boxes
        .map(|item| (item.part.clone(), place(&item.x, &item.y)))
        .collect()
}

fn more(placed: &LevelPlaces) -> &str {
    let row = |row: &&crate::places::RowPlace| row.more && row.part == name("php-folder:app");
    let row = placed.rows.iter().find(row);
    &row.expect("the last row").text
}

#[test]
fn a_hidden_changed_folder_takes_the_place_of_the_last_one_with_no_change() {
    let (_, structure, change) = drawn(&[150]);
    let change = change.expect("a picture for the view Change");
    assert_eq!(problems(&change), Vec::<String>::new());
    let (before, after) = (at(&structure), at(&change));
    let part = name(&folder(150));
    assert!(!before.contains_key(&part));
    // One box goes, and no other box moves.
    let gone = before.iter().filter(|own| !after.contains_key(own.0));
    let [(_, place)] = gone.collect::<Vec<_>>()[..] else {
        panic!("one box");
    };
    assert_eq!(after.get(&part), Some(place));
    for (part, place) in after.iter().filter(|(own, _)| **own != part) {
        assert_eq!(before.get(part), Some(place), "{part}");
    }
    assert_eq!(more(&change), more(&structure));
}

#[test]
fn the_last_row_says_how_many_changed_folders_do_not_fit() {
    let all: Vec<usize> = (100..150).collect();
    let (_, structure, change) = drawn(&all);
    let change = change.expect("a picture for the view Change");
    assert_eq!(problems(&change), Vec::<String>::new());
    let shown = change.boxes.iter().filter(|item| {
        let name = item.part.as_str();
        name.starts_with("php-folder:app/Folder")
    });
    let expected = format!("{}, {} changed", more(&structure), 50 - shown.count());
    assert_eq!(more(&change), expected);
}

#[test]
fn a_change_that_shows_already_needs_no_second_picture() {
    let (level, _, change) = drawn(&[0]);
    assert!(level.in_change.is_none() && change.is_none());
}
