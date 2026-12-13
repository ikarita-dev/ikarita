//! The sections of a page of a part that come from its relations and its
//! items (09c): "Entry points and pages", "Uses", "Used by" and
//! "Neighbours".

use ikarita_model::{Found, Part, StableName};

use super::mermaid::{Class, NEIGHBOUR_LIMIT, PictureBox, picture, too_many_neighbours};
use super::readme::count;
use super::text::{code_link, code_span};
use super::words::{interface_word, relation_fact_word};
use super::{Blocks, Pages};
use crate::levels::{Level, LevelLine};
use crate::neighbours::Neighbour;

/// The text of a section with no item at this level.
const NONE_AT_THIS_LEVEL: &str = "None at this level.";

/// The items of "Entry points and pages" (D33, D43): the entry points,
/// then the pages, of the part and of each part inside it.
pub(crate) fn entry_points(pages: &Pages, part: &Part, path: &str) -> Vec<String> {
    let mut owners = vec![part];
    let mut at = 0;
    while let Some(owner) = owners.get(at) {
        let inside = pages.children(&owner.name);
        owners.extend(inside.iter().copied());
        at += 1;
    }
    let mut points: Vec<_> = owners
        .iter()
        .flat_map(|owner| owner.entry_points.iter().map(move |item| (item, *owner)))
        .collect();
    points.sort_by(|(a, x), (b, y)| a.cmp(b).then_with(|| x.name.cmp(&y.name)));
    let mut templates: Vec<_> = owners
        .iter()
        .flat_map(|owner| owner.pages.iter().map(move |item| (item, *owner)))
        .collect();
    templates.sort_by(|(a, x), (b, y)| a.cmp(b).then_with(|| x.name.cmp(&y.name)));
    let item = |word: &str, label: &str, owner: &Part, place| {
        let mut line = format!("- {word} {}", code_span(label));
        if owner.name != part.name {
            line.push_str(" · ");
            line.push_str(&pages.part_link(path, owner));
        }
        line.push_str(" · ");
        line.push_str(&code_link(path, place));
        line
    };
    let mut lines: Vec<String> = points
        .iter()
        .map(|(point, owner)| {
            item(
                interface_word(point.interface),
                &point.label,
                owner,
                &point.place,
            )
        })
        .chain(
            templates
                .iter()
                .map(|(page, owner)| item("Page", &page.label, owner, &page.place)),
        )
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
            blocks.push(NONE_AT_THIS_LEVEL);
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
                let line = level.and_then(|level| find_line(level, from, to));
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

/// The line of the level from `from` to `to`.
fn find_line<'a>(level: &'a Level, from: &StableName, to: &StableName) -> Option<&'a LevelLine> {
    level
        .lines_of_now()
        .find(|line| &line.from == from && &line.to == to)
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
    let inside = |n: usize| count(n, "relation of a part inside", "relations of parts inside");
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

/// The picture of the neighbours, the sentence above the limit, or the
/// text of no neighbour (D40, D114).
pub(crate) fn neighbours(pages: &Pages, part: &Part) -> String {
    let (Some(item), Some(level)) = (pages.neighbours(&part.name), pages.level_of(&part.name))
    else {
        return NONE_AT_THIS_LEVEL.to_owned();
    };
    if item.uses.is_empty() && item.used_by.is_empty() {
        return NONE_AT_THIS_LEVEL.to_owned();
    }
    if item.uses.len() > NEIGHBOUR_LIMIT || item.used_by.len() > NEIGHBOUR_LIMIT {
        return too_many_neighbours();
    }
    let path = |name: &StableName| pages.path(name);
    let outside = |name: &StableName| {
        level
            .boxes
            .iter()
            .any(|item| &item.part == name && item.band.is_outside())
    };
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
            class: outside(name).then_some(Class::Outside),
        })
    }));
    let lines: Vec<&LevelLine> = level
        .lines_of_now()
        .filter(|line| line.from == part.name || line.to == part.name)
        .collect();
    picture(boxes, None, &lines, &path)
}
