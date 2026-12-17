//! The picture of a level, its limit, and the list of its parts by row
//! (09b, "The limit of a picture", "The list of the parts by row"): level
//! 1 in the README, and the inside of a part.

use std::collections::HashMap;

use ikarita_model::{Part, Role, StableName};

use super::mermaid::{
    BOX_LIMIT, Class, LINE_LIMIT, PictureBox, RANK_LIMIT, level_too_large, picture,
};
use super::words::{outputs, summary};
use super::{Blocks, Pages};
use crate::levels::{Band, Level, LevelLine};
use crate::places::{code_rows, ranks};

/// The paragraph above the rows of level 1.
const ROWS_LEVEL_ONE: &str = "The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.";
/// The same paragraph, when level 1 has an outside service.
const ROWS_LEVEL_ONE_OUTSIDE: &str = "The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores and the outside services are in the last rows.";
/// The sentence after the paragraph of level 1 when it has a job (21d).
const ROWS_JOBS: &str = " The jobs are in the first rows.";
/// The paragraph above the rows of the inside of a part.
const ROWS_INSIDE: &str = "The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.";

/// Adds the picture of the level (or the sentence above the limit), then
/// the list of its parts by row, to the page at `from`.
pub(crate) fn level_blocks(pages: &Pages, level: &Level, from: &str, blocks: &mut Blocks) {
    if level.parts.is_empty() {
        return;
    }
    if below_limit(level) {
        blocks.push(level_picture(pages, level));
    } else {
        blocks.push(level_too_large());
    }
    let has = |role: Role| {
        level
            .parts
            .iter()
            .any(|name| pages.part(name).is_some_and(|part| part.role == role))
    };
    blocks.push(if level.open.is_some() {
        ROWS_INSIDE.to_owned()
    } else {
        let rows = if has(Role::Outside) {
            ROWS_LEVEL_ONE_OUTSIDE
        } else {
            ROWS_LEVEL_ONE
        };
        let jobs = if has(Role::Job) { ROWS_JOBS } else { "" };
        format!("{rows}{jobs}")
    });
    for (number, row) in rows(level).iter().enumerate() {
        blocks.push(format!("### Row {}", number + 1));
        let lines: Vec<String> = row
            .iter()
            .filter_map(|name| pages.part(name))
            .map(|part| row_line(pages, part, from))
            .collect();
        blocks.lines(&lines);
    }
}

/// True when the picture of the level is drawn (09b): at most 10 boxes,
/// 20 lines, and 5 boxes in the largest group of one rank.
pub(crate) fn below_limit(level: &Level) -> bool {
    let boxes: Vec<_> = level.boxes_of_now().collect();
    if boxes.len() > BOX_LIMIT || level.lines_of_now().count() > LINE_LIMIT {
        return false;
    }
    let mut groups: HashMap<usize, usize> = HashMap::new();
    for rank in ranks(&level.picture()) {
        *groups.entry(rank).or_default() += 1;
    }
    let band = |band: Band| boxes.iter().filter(|item| item.band == band).count();
    let largest = groups
        .into_values()
        .chain([
            band(Band::Store),
            band(Band::UsesLevel),
            band(Band::UsedByLevel),
        ])
        .max()
        .unwrap_or(0);
    largest <= RANK_LIMIT
}

/// The picture of a level: for level 1 each part; for the inside of a
/// part, its parts in the `subgraph` and the outside boxes around it.
fn level_picture<'a>(pages: &Pages<'a>, level: &Level) -> String {
    let path = |name: &StableName| pages.path(name);
    let make = |part: &'a Part, class: Option<Class>| PictureBox {
        part,
        path: path(&part.name),
        class,
    };
    let mut outside = Vec::new();
    let mut inside = Vec::new();
    for item in level.boxes_of_now() {
        let Some(part) = pages.part(&item.part) else {
            continue;
        };
        if item.band.is_outside() {
            outside.push(make(part, Some(Class::Outside)));
        } else {
            inside.push(make(part, None));
        }
    }
    let lines: Vec<&LevelLine> = level.lines_of_now().collect();
    let open = level.open.as_ref().and_then(|name| pages.part(name));
    match open {
        Some(open) => picture(outside, Some((make(open, None), inside)), &lines, &path),
        None => {
            inside.extend(outside);
            picture(inside, None, &lines, &path)
        }
    }
}

/// The rows of the level: the rows of the boxes of now of the band `code`
/// or `store` of its places, from the top, each sorted by stable name.
fn rows(level: &Level) -> Vec<Vec<StableName>> {
    let mut rows = code_rows(&level.picture());
    for row in &mut rows {
        row.sort();
    }
    rows
}

/// The line of one part in the list by row:
/// `- <link> · <outputs> · <summary> · uses <u>, used by <b>`.
fn row_line(pages: &Pages, part: &Part, from: &str) -> String {
    let mut line = format!("- {}", pages.part_link(from, part));
    let outputs = outputs(part);
    if !outputs.is_empty() {
        line.push_str(" · ");
        line.push_str(&outputs);
    }
    let (uses, used_by) = pages
        .neighbours(&part.name)
        .map_or((0, 0), |item| (item.uses.len(), item.used_by.len()));
    line.push_str(&format!(
        " · {} · uses {uses}, used by {used_by}",
        summary(part)
    ));
    line
}
