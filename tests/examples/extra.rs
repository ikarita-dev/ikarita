//! The expected files that the core gives besides the map data (03b,
//! 16b): `impact.json` from the reference walk of 07d, for each example
//! with a map, and `change.json` (07c) for the `now` example of a pair,
//! with `<name>-before` as the compared map, and `places.json` (08b).

use std::fs;
use std::path::Path;

use serde::Serialize;

use ikarita::change_json::change_json;
use ikarita_core::impact::{LevelImpact, impact};
use ikarita_core::{CoreMap, page_change, page_levels};
use ikarita_model::StableName;

use super::committed::check_committed;
use super::harness::{Run, Update, difference, map_of, write};
use super::places::check_places;
use super::tree_list::check_list;

/// The name of the expected file of the impact marks.
const IMPACT: &str = "impact.json";
/// The name of the expected file of the change data.
const CHANGE: &str = "change.json";
/// The name of the expected file of the places.
use super::places::PLACES;

/// Compares (or writes) `impact.json` and, for a pair, `change.json`.
///
/// # Errors
///
/// A text that names the first file that is different.
pub fn check_extras(example: &Path, made: &CoreMap, run: &Run) -> Result<(), String> {
    let expected = example.join("expected");
    let wanted = |file: &str| expected.join(file).exists() || run.update == Update::New;
    if wanted(IMPACT) {
        let text = impact_json(&impact(&page_levels(&made.map, None)));
        compare(&expected, IMPACT, &text, run.update)?;
    }
    let compared = match before_of(example) {
        Some(before) if wanted(CHANGE) || wanted(PLACES) => Some(
            map_of(&before.join("repo"), run.readers)
                .map_err(|error| format!("the before example cannot be mapped: {error}"))?,
        ),
        _ => None,
    };
    if let Some(compared) = &compared
        && wanted(CHANGE)
    {
        compare(
            &expected,
            CHANGE,
            &change_json(&page_change(made, compared)),
            run.update,
        )?;
    }
    check_places(
        example,
        made,
        compared.as_ref().map(|compared| &compared.map),
        run,
    )?;
    check_list(example, made)?;
    check_committed(example, made, run)
}

/// The folder `<name>-before` next to the example, when it exists.
fn before_of(example: &Path) -> Option<std::path::PathBuf> {
    let name = example.file_name()?.to_str()?;
    let before = example.with_file_name(format!("{name}-before"));
    before.is_dir().then_some(before)
}

/// Compares the text with the expected file that exists, or writes it in
/// an update mode.
pub fn compare(expected: &Path, file: &str, text: &str, update: Update) -> Result<(), String> {
    let path = expected.join(file);
    match fs::read_to_string(&path) {
        Ok(current) if current == text => Ok(()),
        Ok(_) | Err(_) if update != Update::No => write(&path, text),
        Ok(current) => Err(format!(
            "expected/{file} is different:\n{}",
            difference(&current, text)
        )),
        Err(error) => Err(format!("expected/{file} cannot be read: {error}")),
    }
}

/// The JSON form of `impact.json` (07d), in the form of the map data.
fn impact_json(all: &[LevelImpact]) -> String {
    let data: Vec<LevelData> = all
        .iter()
        .map(|level| LevelData {
            open: level.open.as_ref(),
            selected: level
                .selected
                .iter()
                .map(|item| ImpactData {
                    part: &item.part,
                    boxes: item
                        .boxes
                        .iter()
                        .map(|(part, mark)| BoxData {
                            part,
                            mark: mark.as_str(),
                        })
                        .collect(),
                    lines: item
                        .lines
                        .iter()
                        .map(|(from, to, mark)| LineData {
                            from,
                            to,
                            mark: mark.as_str(),
                        })
                        .collect(),
                })
                .collect(),
        })
        .collect();
    let mut text = serde_json::to_string_pretty(&data).expect("the impact data serializes");
    text.push('\n');
    text
}

#[derive(Serialize)]
struct LevelData<'a> {
    open: Option<&'a StableName>,
    selected: Vec<ImpactData<'a>>,
}

#[derive(Serialize)]
struct ImpactData<'a> {
    part: &'a StableName,
    boxes: Vec<BoxData<'a>>,
    lines: Vec<LineData<'a>>,
}

#[derive(Serialize)]
struct BoxData<'a> {
    part: &'a StableName,
    mark: &'static str,
}

#[derive(Serialize)]
struct LineData<'a> {
    from: &'a StableName,
    to: &'a StableName,
    mark: &'static str,
}
