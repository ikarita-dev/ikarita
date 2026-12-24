//! The README page of the committed map (09c, "The README page", D101):
//! level 1, what the map did not look for, and the parts with no
//! description.

use ikarita_model::{NAME, NotLookedFor};

use super::levels::level_blocks;
use super::request::path_of_a_request;
use super::text::code_link;
use super::to_check::about;
use super::{Blocks, Pages, header};

/// The path of the README, from the folder of the map.
pub(crate) const README: &str = "README.md";

/// The title of the README.
const TITLE: &str = "Map of this repository";

/// The bytes of the README. `version` is the version of the tool.
pub(crate) fn readme(pages: &Pages, version: &str) -> String {
    let mut blocks = Blocks::new();
    let description =
        format!("The map of the architecture of this repository, made from its code by {NAME}.");
    blocks.push(header("Map", TITLE, &description, Some(version)));
    blocks.push(format!("# {TITLE}"));
    blocks.push(format!(
        "{NAME} writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `{NAME} map`. Each part has a page. This page shows the parts at the top of the repository."
    ));
    path_of_a_request(pages, &mut blocks);
    about(pages, &mut blocks);
    blocks.push("## What the map did not look for");
    blocks.lines(&not_looked_for(&pages.map.not_looked_for));
    // The languages that no reader reads (D209): only when there is one,
    // so that the README of a map with none stays the same.
    if !pages.map.not_read.is_empty() {
        blocks.push("## Languages that the map cannot read");
        let lines: Vec<String> = pages
            .map
            .not_read
            .iter()
            .map(|item| {
                format!(
                    "- {}: {}",
                    item.language,
                    count(
                        usize::try_from(item.files).unwrap_or(usize::MAX),
                        "file",
                        "files"
                    )
                )
            })
            .collect();
        blocks.lines(&lines);
    }
    descriptions(pages, &mut blocks);
    blocks.push("## The top of the repository");
    if let Some(level) = pages.levels.first() {
        blocks.push(format!(
            "The top of the repository has {} and {}.",
            count(level.facts.parts, "part", "parts"),
            count(level.facts.relations, "relation", "relations")
        ));
        level_blocks(pages, level, README, &mut blocks);
    }
    blocks.finish()
}

/// A number and its word: `1 part`, `9 parts`.
pub(crate) fn count(n: usize, one: &str, more: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { more })
}

/// One item for each different text, then one sub-item for each place of
/// that text (D46).
fn not_looked_for(entries: &[NotLookedFor]) -> Vec<String> {
    let mut lines = Vec::with_capacity(entries.len());
    let mut last: Option<&str> = None;
    for entry in entries {
        if last != Some(entry.text.as_str()) {
            lines.push(format!("- {}", entry.text));
            last = Some(&entry.text);
        }
        if let Some(place) = &entry.place {
            lines.push(format!("  - {}", code_link(README, place)));
        }
    }
    if lines.is_empty() {
        lines.push("None.".to_owned());
    }
    lines
}

/// `## Descriptions`: the count, the fixed line, and the code parts with
/// no description (D52, D58).
fn descriptions(pages: &Pages, blocks: &mut Blocks) {
    blocks.push("## Descriptions");
    let code: Vec<_> = pages
        .map
        .parts
        .iter()
        .filter(|part| part.needs_description())
        .collect();
    let missing: Vec<_> = code
        .iter()
        .filter(|part| part.description.is_none())
        .collect();
    let verb = if missing.len() == 1 { "has" } else { "have" };
    blocks.push(format!(
        "{} of {} parts {verb} no description.",
        missing.len(),
        code.len()
    ));
    blocks.push(format!(
        "The description of a part is its entry in `{}/descriptions/`, else its doc comment in the code.",
        super::map_folder()
    ));
    if !missing.is_empty() {
        // The parts of the map are sorted by stable name.
        let lines: Vec<String> = missing
            .iter()
            .map(|part| {
                format!(
                    "- {} · {}",
                    pages.part_link(README, part),
                    code_link(README, &part.code)
                )
            })
            .collect();
        blocks.lines(&lines);
    }
}
