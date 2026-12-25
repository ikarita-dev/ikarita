//! `expected/places.json` of each example (03b, 08b, 20b): the places of
//! each picture of the page (the folder pictures included) with no
//! compared map and, for the `now` example of a pair, with `<name>-before`
//! as the compared map; and the checks of 08b, "Tests", on each picture:
//! the property test that no line passes behind a box over each example.

use std::path::Path;

use ikarita::places_json::places_json;
use ikarita_core::places_checks::{problems, rows_of_now};
use ikarita_core::{Band, BoxPlace, CoreMap, LevelPlaces, Look, made_levels, page_levels, places};
use ikarita_model::{Map, Role};

use super::extra::compare;
use super::harness::{Run, Update};
use super::tree_list::list_of;

/// The name of the expected file of the places.
pub const PLACES: &str = "places.json";

/// The places of each picture of the page, in the order of the levels
/// (07b, 20a), with each rule of 08b checked. `repository` is the name in
/// the path row.
///
/// # Errors
///
/// A text with each rule that the places break.
pub fn all_places(
    made: &CoreMap,
    compared: Option<&Map>,
    repository: &str,
) -> Result<Vec<LevelPlaces>, String> {
    let now = &made.map;
    // Each file of the tree has a reason in the facts of the list.
    let list = list_of(made, made.tree.reasons.keys().cloned());
    let all: Vec<LevelPlaces> = made_levels(made, compared)
        .iter()
        .map(|level| {
            let picture = level.page_picture(now, repository);
            places(&picture.with_top(now, &made.tree, &list))
        })
        .collect();
    let broken: Vec<String> = all
        .iter()
        .flat_map(|placed| {
            let open = placed.open.as_ref().map_or("level 1", |name| name.as_str());
            problems(placed)
                .into_iter()
                .chain(beside_its_folder(placed, made))
                .chain(in_its_folder(placed, made))
                .map(move |problem| format!("{open}: {problem}"))
        })
        .collect();
    if broken.is_empty() {
        Ok(all)
    } else {
        Err(format!(
            "the places break a rule of 08b:\n{}",
            broken.join("\n")
        ))
    }
}

/// A part of code beside the box of its own folder (33a, rule 1; D839): the
/// folder is there one time and holds it. An App has the name of its row.
fn beside_its_folder(placed: &LevelPlaces, made: &CoreMap) -> Vec<String> {
    let quiet = placed.quiet.iter().flat_map(|quiet| &quiet.boxes);
    let quiet: Vec<String> = quiet.map(|place| format!("{}/", place.path)).collect();
    let parts = placed.boxes.iter().filter(|item| item.band == Band::Code);
    let parts = parts.filter_map(|item| {
        let mut parts = made.map.parts.iter();
        parts.find(|part| part.name == item.part && part.role == Role::Inside)
    });
    let mut problems = Vec::new();
    for part in parts {
        for folder in quiet.iter().filter(|f| part.code.path.starts_with(*f)) {
            // The parts of two folders: each label starts with its folder.
            let first = folder.split('/').next().unwrap_or_default();
            if !part.label.starts_with(first) {
                problems.push(format!("{} is beside its folder {folder}", part.name));
            }
        }
    }
    problems
}

/// Each box of a flow whose file is in an open folder is in the frame of this
/// folder, and no other box is (33a, rule 1; 33c).
fn in_its_folder(placed: &LevelPlaces, made: &CoreMap) -> Vec<String> {
    if placed.flow.is_none() {
        return Vec::new();
    }
    let boxes = placed.boxes.iter().filter(|item| item.look.is_some());
    let (frames, items): (Vec<_>, Vec<_>) = boxes.partition(|item| item.look == Some(Look::Frame));
    let is_in = |item: &BoxPlace, frame: &BoxPlace| {
        let (x, y) = (item.x.value(), item.y.value());
        let (left, top) = (frame.x.value(), frame.y.value());
        x > left && x < left + frame.width.value() && y > top && y < top + frame.height.value()
    };
    let mut problems = Vec::new();
    for item in items.iter().filter(|item| !item.removed) {
        let name = &item.part;
        let part = made.map.parts.iter().find(|part| part.name == *name);
        let path = part.map_or(name.key(), |part| part.code.path.as_str());
        for frame in &frames {
            let folder = format!("{}/", frame.part.key());
            // The frame of a module holds its code, from each folder (33e).
            let is_module = frame.name.as_ref().is_some_and(|name| !name.ends_with('/'));
            let belongs = if is_module {
                !part.is_some_and(ikarita_model::Part::is_folder_part)
            } else {
                path.starts_with(&folder)
            };
            if belongs != is_in(item, frame) {
                problems.push(format!("{name} ({path}) and the frame {folder}"));
            }
        }
    }
    problems
}

/// Compares (or writes) `places.json`. `compared` is the map of
/// `<name>-before` for the `now` example of a pair.
///
/// # Errors
///
/// A text when the file is different or a rule of 08b is broken.
pub fn check_places(
    example: &Path,
    made: &CoreMap,
    compared: Option<&Map>,
    run: &Run,
) -> Result<(), String> {
    let expected = example.join("expected");
    if !expected.join(PLACES).exists() && run.update != Update::New {
        return Ok(());
    }
    let name = example
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let now = all_places(made, None, &name)?;
    let with = compared
        .map(|compared| all_places(made, Some(compared), &name))
        .transpose()?;
    if let Some(with) = &with {
        same_rows_of_now(&now, with)?;
    }
    let text = places_json(&now, with.as_deref());
    // 6. A second run gives the same bytes.
    let again = places_json(
        &all_places(made, None, &name)?,
        compared
            .map(|compared| all_places(made, Some(compared), &name))
            .transpose()?
            .as_deref(),
    );
    if again != text {
        return Err("a second run of the places gave different bytes".to_owned());
    }
    compare(&expected, PLACES, &text, run.update)
}

/// Check 4 of 08b: with and without the compared point, the rows of now
/// are in the same order, and each part of now has the same row among
/// them and the same place in its row.
///
/// # Errors
///
/// A text that names the first level that is different.
pub fn same_rows_of_now(now: &[LevelPlaces], with: &[LevelPlaces]) -> Result<(), String> {
    for placed in now {
        let other = with.iter().find(|other| other.open == placed.open);
        let Some(other) = other else {
            return Err(format!(
                "the level {:?} has no places with the compared map",
                placed.open
            ));
        };
        if rows_of_now(placed) != rows_of_now(other) {
            return Err(format!(
                "the rows of now of the level {:?} change with the compared map",
                placed.open
            ));
        }
    }
    Ok(())
}

/// The places of each picture of `example-fleet` (the folder `crates/`:
/// 24 parts and 140 lines), with and without the compared map, in less
/// than this.
const LIMIT: std::time::Duration = std::time::Duration::from_secs(2);

#[test]
fn the_places_of_example_fleet_are_fast() {
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn ikarita_model::Reader> = readers.iter().map(AsRef::as_ref).collect();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    let map = |name: &str| {
        super::harness::map_of(&examples.join(name).join("repo"), &readers)
            .unwrap_or_else(|error| panic!("{name} is mapped: {error}"))
    };
    let (now, before) = (map("example-fleet"), map("example-fleet-before"));
    let started = std::time::Instant::now();
    let alone: Vec<LevelPlaces> = page_levels(&now.map, None)
        .iter()
        .map(|level| places(&level.page_picture(&now.map, "example-fleet")))
        .collect();
    let with: Vec<LevelPlaces> = page_levels(&now.map, Some(&before.map))
        .iter()
        .map(|level| places(&level.page_picture(&now.map, "example-fleet")))
        .collect();
    let took = started.elapsed();
    eprintln!(
        "example-fleet: the places of {} levels, two times, took {took:?}",
        alone.len()
    );
    assert!(took < LIMIT, "it took {took:?}");
    let first = &alone[0];
    assert_eq!((first.boxes.len(), first.lines.len()), (7, 5));
    let crates = alone
        .iter()
        .find(|placed| {
            placed
                .open
                .as_ref()
                .is_some_and(|open| open.as_str() == "dir:crates")
        })
        .expect("the folder crates/");
    assert_eq!(crates.lines.len(), 140);
    assert_eq!(with.len(), alone.len());
}

/// The rule of 12b, "Where a line meets a box": on each level of
/// `example-shop` and `example-fleet`, alone and with `<name>-before` as
/// the compared map, no line ends or passes under a word of a mark that a
/// box can carry, so each arrow head is seen whole.
#[test]
fn no_line_meets_the_word_of_a_mark_in_example_shop_and_example_fleet() {
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn ikarita_model::Reader> = readers.iter().map(AsRef::as_ref).collect();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    let map = |name: &str| {
        super::harness::map_of(&examples.join(name).join("repo"), &readers)
            .unwrap_or_else(|error| panic!("{name} is mapped: {error}"))
    };
    let mut broken = Vec::new();
    for name in ["example-shop", "example-fleet"] {
        let (now, before) = (map(name), map(&format!("{name}-before")));
        for compared in [None, Some(&before.map)] {
            for level in page_levels(&now.map, compared) {
                let placed = places(&level.page_picture(&now.map, name));
                let open = placed.open.as_ref().map_or("level 1", |open| open.as_str());
                for problem in ikarita_core::places_checks::word_problems(&placed) {
                    broken.push(format!("{name}, {open}: {problem}"));
                }
            }
        }
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}
