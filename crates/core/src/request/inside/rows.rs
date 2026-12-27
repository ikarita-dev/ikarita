//! The rows of an open folder: its files in the order of the flow, and the
//! files of each folder in it while there is room.

use std::collections::BTreeSet;

use super::files::Files;
use super::row;
use crate::request::folders::urls;
use crate::request::numbers::count;
use crate::request::{Item, Look};

/// The most rows of the picture of a folder.
const MOST: usize = 12;
/// The rows that the head of a folder needs.
const HEAD: usize = 2;
/// The most rows of one folder in it.
const MOST_BELOW: usize = 6;

impl Files<'_> {
    /// The parts directly in a part, in the order of the flow: a file with a
    /// URL, then each file that the ones before it use, then the others;
    /// the folders last.
    fn in_flow(&self, at: usize) -> Vec<usize> {
        let mut all = self.index.children[at].clone();
        all.sort_by_key(|&at| {
            let has_urls = self
                .files_below(at)
                .iter()
                .any(|&at| !urls(self.part(at)).is_empty());
            (
                self.is_folder(at),
                !has_urls,
                self.part(at).label.as_str(),
                at,
            )
        });
        let own: BTreeSet<usize> = all.iter().copied().collect();
        let mut order: Vec<usize> = Vec::new();
        for start in all {
            let mut next = vec![start];
            while let Some(at) = next.pop() {
                if order.contains(&at) {
                    continue;
                }
                order.push(at);
                if self.is_folder(at) {
                    continue;
                }
                let used = self.from(at).map(|own| own.to);
                let mut used: Vec<usize> = used
                    .filter(|to| own.contains(to) && !self.is_folder(*to))
                    .collect();
                used.reverse();
                next.extend(used);
            }
        }
        order
    }

    /// How many parts directly in the folder have no row.
    pub(super) fn hidden(&self) -> usize {
        self.index.children[self.open].len().saturating_sub(MOST)
    }

    pub(super) fn rows(&self) -> Vec<Item> {
        let mut all = self.in_flow(self.open);
        all.truncate(MOST);
        let mut room = MOST.saturating_sub(all.len());
        let mut items = Vec::new();
        for at in all {
            let mut item = self.row(at);
            let inside = self.in_flow(at);
            let rows = inside.len().min(MOST_BELOW);
            if self.is_folder(at) && !inside.is_empty() && rows + HEAD <= room {
                room -= rows + HEAD;
                item.look = Look::Frame;
                item.text = None;
                item.about = None;
                item.more.count = inside.len() - rows;
                item.items = inside.iter().take(rows).map(|&at| self.row(at)).collect();
            }
            items.push(item);
        }
        items
    }

    fn row(&self, at: usize) -> Item {
        let part = self.part(at);
        let end = if self.is_folder(at) { "/" } else { "" };
        let mut item = row(&part.name, format!("{}{end}", part.label), self.does(at));
        let description = part.description.as_ref();
        item.about = description.map(|own| own.summary.clone());
        item
    }

    /// The words of a closed folder: `2 pages, 1 URL`, or its files.
    pub(super) fn holds(&self, at: usize) -> String {
        let files = self.files_below(at);
        let pages: usize = files.iter().map(|&at| self.part(at).pages.len()).sum();
        let all: usize = files.iter().map(|&at| urls(self.part(at)).len()).sum();
        // The page of the folder itself, as in the first picture.
        let own = self.index.children[at]
            .iter()
            .filter(|at| !self.is_folder(**at));
        let own: Vec<String> = own.flat_map(|&at| urls(self.part(at))).collect();
        if let [own] = own.as_slice() {
            return match all - 1 {
                0 => own.clone(),
                more => format!("{own} · +{more} below"),
            };
        }
        let words = [(pages, "page", "pages"), (all - pages, "URL", "URLs")];
        let words: Vec<String> = words
            .iter()
            .filter(|(number, _, _)| *number > 0)
            .map(|(number, one, many)| count(*number, one, many))
            .collect();
        match words.is_empty() {
            true => count(files.len(), "file", "files"),
            false => words.join(", "),
        }
    }
}

/// The files that only the compared map has, in the folder where they were.
pub(super) fn add_removed(items: &mut Vec<Item>, now: &Files, old: &Files) {
    for &at in &old.own {
        let part = old.part(at);
        if now.index.find(&part.name).is_some() || old.is_folder(at) {
            continue;
        }
        let mut item = old.row(at);
        item.removed = true;
        let holder = part.parent.as_ref();
        let frame = items
            .iter_mut()
            .find(|own| own.look == Look::Frame && Some(&own.part) == holder);
        match frame {
            Some(frame) => frame.items.push(item),
            None => {
                item.name = old.name_in(at);
                items.push(item);
            }
        }
    }
}
