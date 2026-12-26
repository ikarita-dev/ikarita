//! The lines from a library of the repository to a service or a store that
//! the App names and that no box of the App calls (33a, D975): the box had
//! no line, and the library beside it did the work.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Role, StableName};

use super::LineLook;
use super::alone::Uses;
use super::data::find;
use super::lines::{Boxes, Pairs};
use crate::levels::Index;

/// Each line from a library with a box to a service or a store with a box.
/// `own` are the lines of the boxes of the App, and `uses` its services.
pub(super) fn all(boxes: &Boxes, index: &Index, uses: &Uses, own: &Pairs) -> Pairs {
    let is_library = |name: &StableName| {
        find(index.map, name).is_some_and(|part| !matches!(part.role, Role::Outside | Role::Data))
    };
    let drawn: BTreeSet<&StableName> = own
        .keys()
        .map(|(_, to)| to)
        .filter(|to| !boxes.items.contains_key(to) && is_library(to))
        .collect();
    let named: BTreeSet<&StableName> = uses.iter().map(|(_, relation)| &relation.to).collect();
    let mut found = Pairs::new();
    for (number, relation) in index.map.relations.iter().enumerate() {
        let from = index
            .find(&relation.from)
            .filter(|_| named.contains(&relation.to));
        let Some(from) = from else { continue };
        for library in boxes.ends(index, &index.chains[from]) {
            if drawn.contains(library) {
                let pair = (library.clone(), relation.to.clone());
                found.entry(pair).or_default().push(number);
            }
        }
    }
    found
}

/// The lines of `all` to a box with no other line. A line of a quiet box is
/// no line at rest (D759).
pub(super) fn needed(boxes: &Boxes, own: &Pairs, all: &Pairs) -> Pairs {
    let has_line = |service: &StableName| {
        let mut lines = own.keys();
        lines.any(|(from, to)| to == service && !boxes.quiet.contains(from))
    };
    let lines = all.iter().filter(|((_, to), _)| !has_line(to));
    lines
        .map(|(pair, behind)| (pair.clone(), behind.clone()))
        .collect()
}

/// One line at rest for each service: the one with the most relations. The
/// lines of the other libraries show with their box.
pub(super) fn show_one(pairs: &Pairs, libraries: &Pairs, looks: &mut [LineLook]) {
    let mut lines: BTreeMap<&StableName, Vec<usize>> = BTreeMap::new();
    for (at, pair) in pairs.keys().enumerate() {
        if libraries.contains_key(pair) {
            lines.entry(&pair.1).or_default().push(at);
        }
    }
    let sizes: Vec<usize> = pairs.values().map(Vec::len).collect();
    for lines in lines.into_values() {
        let most = lines.iter().rev().max_by_key(|&&at| sizes[at]).copied();
        for at in lines.into_iter().filter(|at| Some(*at) != most) {
            looks[at] = LineLook {
                word: None,
                quiet: true,
            };
        }
    }
}
