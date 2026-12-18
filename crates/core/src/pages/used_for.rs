//! `## Used for` of the page of an outside service, a web address and a
//! data store (22d, D322): each part that uses it, grouped by the path of
//! its parent, with its description and how the code reaches it. The
//! page lists each row; only the card folds the rows with no description
//! (D325).

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Part, Relation, StableName};

use super::text::code_span;
use super::words::{relation_fact_word, summary};
use super::{Blocks, Pages};

/// The text of a section with no row.
const NO_USER: &str = "No part of the code uses it in this map.";

/// Adds `## Used for` of `part` to the blocks.
pub(crate) fn used_for(pages: &Pages, part: &Part, path: &str, blocks: &mut Blocks) {
    blocks.push("## Used for");
    let found: BTreeMap<&StableName, &Relation> = pages
        .map
        .relations
        .iter()
        .filter(|relation| relation.to == part.name && pages.part(&relation.from).is_some())
        .map(|relation| (&relation.from, relation))
        .collect();
    // A part that holds another user is no row: the part inside says more.
    let holders: BTreeSet<&StableName> = found
        .keys()
        .flat_map(|name| above(pages, name).into_iter().map(|up| &up.name))
        .collect();
    let mut groups: BTreeMap<String, Vec<(&Part, &Relation)>> = BTreeMap::new();
    for (name, relation) in &found {
        if holders.contains(name) {
            continue;
        }
        let Some(user) = pages.part(name) else {
            continue;
        };
        let labels: Vec<&str> = above(pages, name)
            .iter()
            .rev()
            .map(|up| up.label.as_str())
            .collect();
        groups
            .entry(labels.join(" › "))
            .or_default()
            .push((user, relation));
    }
    if groups.is_empty() {
        blocks.push(NO_USER);
        return;
    }
    for (group, mut rows) in groups {
        if !group.is_empty() {
            blocks.push(code_span(&format!("{group} ›")));
        }
        rows.sort_by(|(a, _), (b, _)| a.label.cmp(&b.label).then_with(|| a.name.cmp(&b.name)));
        let lines: Vec<String> = rows
            .iter()
            .map(|(user, relation)| row(pages, path, user, relation))
            .collect();
        blocks.lines(&lines);
    }
}

/// The parts above a part, its parent first.
fn above<'a>(pages: &Pages<'a>, name: &StableName) -> Vec<&'a Part> {
    let mut list = Vec::new();
    let mut at = pages.part(name).and_then(|part| part.parent.as_ref());
    while let Some(up) = at.and_then(|up| pages.part(up)) {
        if list.len() > pages.map.parts.len() {
            break;
        }
        list.push(up);
        at = up.parent.as_ref();
    }
    list
}

/// `- <link>: <description> <How>.`: each fact of the relation once.
fn row(pages: &Pages, path: &str, user: &Part, relation: &Relation) -> String {
    let mut words: Vec<String> = Vec::new();
    for found in &relation.found {
        let word = relation_fact_word(found.fact, found.name.as_deref());
        if !words.contains(&word) {
            words.push(word);
        }
    }
    let mut how = words.join(", ");
    if let Some(first) = how.get(..1) {
        how = format!("{}{}", first.to_uppercase(), &how[1..]);
    }
    format!(
        "- {}: {} {how}.",
        pages.part_link(path, user),
        summary(user)
    )
}
