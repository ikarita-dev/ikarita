//! The sections of a page of a part that come from its relations and its
//! items (09c): "Entry points and pages", "Uses", "Used by" and
//! "Neighbours".

use std::collections::HashMap;

use ikarita_model::{FactKind, Found, Part, StableName};

use super::mermaid::{Class, NEIGHBOUR_LIMIT, PictureBox, picture, too_many_neighbours};
use super::readme::count;
use super::text::{code_link, code_prefix};
use super::words::relation_fact_word;
use super::{Blocks, Pages};
use crate::levels::LevelLine;
use crate::neighbours::Neighbour;

/// The text of a section with no item.
const NONE: &str = "None.";

/// The items of "Entry points and pages" (D33, D43): the entry points,
/// then the pages, of the part and of each part inside it.
pub(crate) fn entry_points(pages: &Pages, part: &Part, path: &str) -> Vec<String> {
    // Only the parts with an entry point or a page below them are walked.
    let mut owners: Vec<&Part> = Vec::new();
    if pages.has_items(&part.name) {
        owners.push(part);
    }
    let mut at = 0;
    while let Some(owner) = owners.get(at) {
        let inside = pages.children(&owner.name);
        owners.extend(inside.iter().copied().filter(|p| pages.has_items(&p.name)));
        at += 1;
    }
    let mut items: Vec<usize> = owners
        .iter()
        .flat_map(|owner| pages.items.of(&owner.name).iter().copied())
        .collect();
    items.sort_unstable();
    // The link to each part and the start of the code links are the same
    // for each item of this page.
    let mut links: HashMap<&StableName, String> = HashMap::new();
    let prefix = code_prefix(path);
    let mut lines: Vec<String> = items
        .iter()
        .map(|at| {
            let item = &pages.items.list[*at];
            let mut line = item.head.clone();
            if item.owner.name != part.name {
                line.push_str(" · ");
                line.push_str(
                    links
                        .entry(&item.owner.name)
                        .or_insert_with(|| pages.part_link(path, item.owner)),
                );
            }
            line.push_str(" · [");
            line.push_str(&item.text);
            line.push_str("](");
            line.push_str(&prefix);
            line.push_str(&item.target);
            line.push(')');
            line
        })
        .collect();
    if lines.is_empty() {
        lines.push("None.".to_owned());
    }
    lines
}

/// `## Uses` and `## Used by` (D43, D48, D49).
pub(crate) fn uses_and_used_by(pages: &Pages, part: &Part, path: &str, blocks: &mut Blocks) {
    let item = pages.neighbours(&part.name);
    let level = pages.level_of(&part.name);
    let empty = Vec::new();
    for (heading, list, indirect, uses) in [
        (
            "## Uses",
            item.map_or(&empty, |item| &item.uses),
            item.map_or(0, |item| item.indirect_uses),
            true,
        ),
        (
            "## Used by",
            item.map_or(&empty, |item| &item.used_by),
            item.map_or(0, |item| item.indirect_used_by),
            false,
        ),
    ] {
        blocks.push(heading);
        if list.is_empty() {
            blocks.push(NONE);
            continue;
        }
        let lines: Vec<String> = list
            .iter()
            .filter_map(|other| {
                let (from, to) = if uses {
                    (&part.name, &other.part)
                } else {
                    (&other.part, &part.name)
                };
                let line = level.and_then(|level| level.line(from, to));
                relation_item(pages, path, other, line)
            })
            .collect();
        blocks.lines(&lines);
        if indirect != 0 {
            blocks.push(format!(
                "Indirect: {}, through the parts above.",
                count(indirect, "more part", "more parts")
            ));
        }
    }
}

/// `- <link> · <exact or approximate> · <how> · <code link>`.
fn relation_item(
    pages: &Pages,
    path: &str,
    other: &Neighbour,
    line: Option<&LevelLine>,
) -> Option<String> {
    let target = pages.part(&other.part)?;
    let exact = if other.exact { "exact" } else { "approximate" };
    let inside = |n: usize| {
        let mut words = folder_reads(pages, line);
        words.push(count(
            n,
            "relation of a part inside",
            "relations of parts inside",
        ));
        words.join(", ")
    };
    let how = match &other.direct {
        Some(direct) => {
            let mut words: Vec<String> = Vec::new();
            for found in &direct.found {
                let word = relation_fact_word(found.fact, found.name.as_deref());
                if !words.contains(&word) {
                    words.push(word);
                }
            }
            let mut how = words.join(", ");
            if other.inside_count != 0 {
                how.push_str(", and ");
                how.push_str(&inside(other.inside_count));
            }
            how
        }
        None => inside(other.inside_count),
    };
    let first: Option<&Found> = match &other.direct {
        Some(direct) => direct.found.first(),
        None => line
            .and_then(|line| line.behind.first())
            .and_then(|key| pages.relation(&key.from, &key.to))
            .and_then(|relation| relation.found.first()),
    };
    let mut text = format!("- {} · {exact} · {how}", pages.part_link(path, target));
    if let Some(found) = first {
        text.push_str(" · ");
        text.push_str(&code_link(path, &found.place));
    }
    Some(text)
}

/// The words "reads `public`" of the relations of parts inside a line that
/// read a folder (28a): the line can go to the whole App of the folder.
fn folder_reads(pages: &Pages, line: Option<&LevelLine>) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for key in line.map_or(&[][..], |line| &line.behind) {
        for found in pages
            .relation(&key.from, &key.to)
            .map_or(&[][..], |relation| &relation.found)
        {
            let word = relation_fact_word(found.fact, found.name.as_deref());
            if found.fact == FactKind::ReadsFolder && !words.contains(&word) {
                words.push(word);
            }
        }
    }
    words
}

/// The picture of the neighbours, the sentence above the limit, or the
/// text of no neighbour (D40, D114).
pub(crate) fn neighbours(pages: &Pages, part: &Part) -> String {
    let (Some(item), Some(level)) = (pages.neighbours(&part.name), pages.level_of(&part.name))
    else {
        return NONE.to_owned();
    };
    if item.uses.is_empty() && item.used_by.is_empty() {
        return NONE.to_owned();
    }
    if item.uses.len() > NEIGHBOUR_LIMIT || item.used_by.len() > NEIGHBOUR_LIMIT {
        return too_many_neighbours();
    }
    let path = |name: &StableName| pages.path(name);
    let mut names: Vec<&StableName> = item
        .uses
        .iter()
        .chain(&item.used_by)
        .map(|other| &other.part)
        .collect();
    names.sort();
    names.dedup();
    let mut boxes = vec![PictureBox {
        part,
        path: path(&part.name),
        class: Some(Class::This),
    }];
    boxes.extend(names.into_iter().filter_map(|name| {
        Some(PictureBox {
            part: pages.part(name)?,
            path: path(name),
            class: level.is_outside(name).then_some(Class::Outside),
        })
    }));
    picture(boxes, None, level.lines_of(&part.name), &path)
}
