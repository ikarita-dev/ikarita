//! The items of "Entry points and pages" (D33, D43), made one time for
//! the whole map. The page of a part lists the items of the part and of
//! each part inside it, so one item is on the page of its part and on the
//! page of each part above it. The text of an item is the same on each of
//! these pages; only its links change. Each page adds only the links.

use std::collections::HashMap;

use ikarita_model::{Map, Part, StableName};

use super::text::{code_link_parts, code_span};
use super::words::interface_word;

/// One item, with the text that is the same on each page.
pub(crate) struct Item<'a> {
    /// The part of the item.
    pub owner: &'a Part,
    /// `- <word> <label>`.
    pub head: String,
    /// The text of the code link.
    pub text: String,
    /// The target of the code link after the `../` of its page.
    pub target: String,
}

/// The items of the map in the order of the pages: the entry points by
/// entry point, then by part; then the pages by page, then by part.
pub(crate) struct Items<'a> {
    pub list: Vec<Item<'a>>,
    /// The places in `list` of the items of each part with items.
    own: HashMap<&'a StableName, Vec<usize>>,
}

impl<'a> Items<'a> {
    pub(crate) fn new(map: &'a Map) -> Self {
        let mut points: Vec<_> = map
            .parts
            .iter()
            .flat_map(|owner| owner.entry_points.iter().map(move |item| (item, owner)))
            .collect();
        points.sort_by(|(a, x), (b, y)| a.cmp(b).then_with(|| x.name.cmp(&y.name)));
        let mut templates: Vec<_> = map
            .parts
            .iter()
            .flat_map(|owner| owner.pages.iter().map(move |item| (item, owner)))
            .collect();
        templates.sort_by(|(a, x), (b, y)| a.cmp(b).then_with(|| x.name.cmp(&y.name)));
        let points = points.into_iter().map(|(point, owner)| {
            (
                interface_word(point.interface),
                &point.label,
                &point.place,
                owner,
            )
        });
        let templates = templates
            .into_iter()
            .map(|(page, owner)| ("Page", &page.label, &page.place, owner));
        let mut own: HashMap<&StableName, Vec<usize>> = HashMap::new();
        let list = points
            .chain(templates)
            .enumerate()
            .map(|(at, (word, label, place, owner))| {
                own.entry(&owner.name).or_default().push(at);
                let (text, target) = code_link_parts(place);
                Item {
                    owner,
                    head: format!("- {word} {}", code_span(label)),
                    text,
                    target,
                }
            })
            .collect();
        Items { list, own }
    }

    /// The places in `list` of the items of one part, in order.
    pub(crate) fn of(&self, name: &StableName) -> &[usize] {
        self.own.get(name).map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
mod tests;
