//! `expected/places.json` of each example (03b, 08b): the places of each
//! level with no compared map and, for the `now` example of a pair, with
//! `<name>-before` as the compared map; and the checks of 08b, "Tests",
//! on each level.

use std::path::Path;

use ikarita::places_json::places_json;
use ikarita_core::places_checks::{problems, rows_of_now};
use ikarita_core::{CoreMap, LevelPlaces, levels, places};
use ikarita_model::Map;

use super::extra::compare;
use super::harness::{Run, Update};

/// The name of the expected file of the places.
pub const PLACES: &str = "places.json";

/// The places of each level of the map, in the order of the levels (07b),
/// with each rule of 08b checked.
///
/// # Errors
///
/// A text with each rule that the places break.
pub fn all_places(now: &Map, compared: Option<&Map>) -> Result<Vec<LevelPlaces>, String> {
    let all: Vec<LevelPlaces> = levels(now, compared)
        .iter()
        .map(|level| places(&level.picture()))
        .collect();
    let broken: Vec<String> = all
        .iter()
        .flat_map(|placed| {
            let open = placed.open.as_ref().map_or("level 1", |name| name.as_str());
            problems(placed)
                .into_iter()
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
    let now = all_places(&made.map, None)?;
    let with = compared
        .map(|compared| all_places(&made.map, Some(compared)))
        .transpose()?;
    if let Some(with) = &with {
        same_rows_of_now(&now, with)?;
    }
    let text = places_json(&now, with.as_deref());
    // 6. A second run gives the same bytes.
    let again = places_json(
        &all_places(&made.map, None)?,
        compared
            .map(|compared| all_places(&made.map, Some(compared)))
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

/// The places of each level of `example-fleet` (level 1: 31 parts and
/// 140 lines), with and without the compared map, in less than this.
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
    let alone: Vec<LevelPlaces> = levels(&now.map, None)
        .iter()
        .map(|level| places(&level.picture()))
        .collect();
    let with: Vec<LevelPlaces> = levels(&now.map, Some(&before.map))
        .iter()
        .map(|level| places(&level.picture()))
        .collect();
    let took = started.elapsed();
    eprintln!(
        "example-fleet: the places of {} levels, two times, took {took:?}",
        alone.len()
    );
    assert!(took < LIMIT, "it took {took:?}");
    let first = &alone[0];
    assert_eq!((first.boxes.len(), first.lines.len()), (31, 140));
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
            for level in levels(&now.map, compared) {
                let placed = places(&level.picture());
                let open = placed.open.as_ref().map_or("level 1", |open| open.as_str());
                for problem in ikarita_core::places_checks::word_problems(&placed) {
                    broken.push(format!("{name}, {open}: {problem}"));
                }
            }
        }
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}
