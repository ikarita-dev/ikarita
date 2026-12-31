//! The rows of an open folder: its files in the order of the flow, and the
//! files of each folder in it while there is room.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{FactName, TEMPLATE_FOLDER};

use super::files::Files;
use super::layout::fitting;
use super::row;
use crate::request::changed::{Choice, More, choose};
use crate::request::folders::urls;
use crate::request::numbers::count;
use crate::request::{Item, Look};

/// The most rows of the picture of a folder.
pub(in crate::request) const MOST: usize = 12;
/// The rows that the head of a folder needs.
const HEAD: usize = 2;
/// The most rows of one folder in it.
const MOST_BELOW: usize = 6;
/// The fewest rows of a folder in it, in an App of Python.
const LEAST_BELOW: usize = 3;

impl Files<'_> {
    /// The parts directly in a part, in the order of the flow: a file with a
    /// URL, then each file that the ones before it use, then the others;
    /// the folders last, and first of them the one with the tables.
    fn in_flow(&self, at: usize) -> Vec<usize> {
        let mut all = self.index.children[at].clone();
        all.sort_by_key(|&at| {
            let has_urls = self
                .files_below(at)
                .iter()
                .any(|&at| !urls(self.part(at)).is_empty())
                || self.has_unread(at);
            let asking = Reverse(self.asking(at));
            let used = match self.is_crate && self.is_folder(at) {
                true => self.used(at),
                false => 0,
            };
            let order = (asking, Reverse(used));
            (self.is_folder(at), !has_urls, order, self.label(at), at)
        });
        let own: BTreeSet<usize> = all.iter().copied().collect();
        let mut order: Vec<usize> = Vec::new();
        // The files with a URL first: in a crate, any file can be one.
        if self.is_crate {
            order.extend(self.with_routes(&all));
        }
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

    /// How many files of a folder ask the data or a service, in an App with
    /// short words.
    pub(super) fn asking(&self, at: usize) -> usize {
        if !self.joins || !self.is_folder(at) {
            return 0;
        }
        let files = self.files_below(at);
        files.into_iter().filter(|&at| self.asks(at)).count()
    }

    /// True for a folder whose rows would say nothing beside one that asks
    /// the data: `Entity/` beside `Table/`. The names of templates say what
    /// a person sees.
    fn says_nothing(&self, at: usize, all: &[usize]) -> bool {
        // The code of the tests is no part of what the app does.
        self.is_helper(at)
            || self.joins
                && !self.is_templates(at)
                && all.iter().any(|&other| self.asking(other) > 0)
                && self
                    .files_below(at)
                    .iter()
                    .all(|&at| self.does(at).is_none())
    }

    fn is_templates(&self, at: usize) -> bool {
        !self.index.is_folder(at) && self.part(at).kind.as_str() == TEMPLATE_FOLDER.value
    }

    /// The files of a folder with rows of its own: the ones that say the most
    /// when not all have room.
    fn inside(&self, at: usize) -> Vec<usize> {
        match self.joins && self.index.children[at].len() > MOST_BELOW {
            true => self.by_rank(at),
            false => self.in_flow(at),
        }
    }

    /// The rows of the folder, and what has none. Few parts are in the order
    /// of the flow; a full folder has the rows that say the most, and each
    /// one with `in_full`. The number is the one of the rows that the short
    /// picture has too.
    pub(super) fn rows(&self, in_full: bool) -> (Vec<Item>, More, usize) {
        let is_full = self.index.children[self.open].len() > MOST;
        if !is_full {
            let all = self.in_flow(self.open);
            let own = self.file_row(self.open);
            let mut room = (MOST - all.len()).saturating_sub(usize::from(own.is_some()));
            let first = all
                .iter()
                .copied()
                .find(|&at| !self.is_crate || self.is_folder(at));
            let items = all.iter().map(|&at| {
                let inside = self.index.children[at].len();
                let head = HEAD + usize::from(self.file_row(at).is_some());
                let mut rows = inside.min(MOST_BELOW);
                // The folder with the tables is open, with fewer rows.
                if (self.is_crate || self.asking(at) > 0) && Some(at) == first {
                    rows = rows.min(room.saturating_sub(head));
                }
                // One file of thirty says nothing of the folder.
                let is_few = self.is_python() && rows < LEAST_BELOW.min(inside);
                let fits = rows > 0 && !is_few && rows + head <= room;
                if self.is_folder(at) && fits && !self.says_nothing(at, &all) {
                    room -= rows + head;
                    return self.frame(at, self.inside(at), rows);
                }
                self.row(at)
            });
            let items = own.into_iter().chain(items);
            return (items.collect(), More::default(), 0);
        }
        let all = self.by_rank(self.open);
        let own = self.file_row(self.open);
        let mut room = MOST - usize::from(own.is_some());
        let fits = |at: &&usize| {
            let rows = self.first_rows(**at);
            let needs = if rows > 0 { rows + HEAD } else { 1 };
            let is_free = needs <= room;
            room = room.saturating_sub(needs);
            is_free
        };
        let first = all.iter().take_while(fits).count();
        let (shown, more) = self.choose(&all, if in_full { all.len() } else { first });
        let items = shown.into_iter().enumerate().map(|(place, at)| {
            let rows = self.first_rows(at);
            let mut item = match rows {
                0 => self.row(at),
                _ => self.frame(at, self.by_rank(at), rows),
            };
            if rows == 0 {
                item.text = item.text.or_else(|| self.used_by(at));
            }
            // The card has the description of the other rows.
            if in_full && place >= first {
                item.about = None;
                for own in &mut item.items {
                    own.about = None;
                }
            }
            item
        });
        let first = if in_full {
            first + usize::from(own.is_some())
        } else {
            0
        };
        (own.into_iter().chain(items).collect(), more, first)
    }

    /// How many rows a folder in a full folder needs: the ones of the first
    /// picture that are in it.
    fn first_rows(&self, at: usize) -> usize {
        if !self.is_folder(at) {
            return 0;
        }
        let mut inside = self.index.children[at].clone();
        inside.retain(|&at| {
            let files = self.files_below(at);
            files.iter().any(|at| self.helpers.contains_key(at))
        });
        inside.len().min(MOST_BELOW)
    }

    fn frame(&self, at: usize, inside: Vec<usize>, rows: usize) -> Item {
        let mut item = self.row(at);
        item.look = Look::Frame;
        item.text = None;
        item.about = None;
        let (shown, more) = self.choose(&inside, rows);
        item.more = more;
        let own = self.file_row(at);
        let shown = shown.into_iter().map(|at| self.row(at));
        item.items = own.into_iter().chain(shown).collect();
        item
    }

    /// The first ones of a list, with the changed ones in the view Change
    /// (33a).
    pub(super) fn choose(&self, all: &[usize], room: usize) -> (Vec<usize>, More) {
        let choices = all.iter().map(|&at| Choice {
            first: false,
            changed: self.is_changed(at),
        });
        let choices: Vec<Choice> = choices.collect();
        let order: Vec<usize> = (0..all.len()).collect();
        let (shown, changed) = choose(&choices, &order, room);
        let shown = order.into_iter().filter(|at| shown.contains(at));
        let shown: Vec<usize> = shown.map(|at| all[at]).collect();
        let count = all.len() - shown.len();
        (shown, More { count, changed })
    }

    pub(super) fn is_changed(&self, at: usize) -> bool {
        self.changed
            .is_some_and(|own| own.part(self.index.name(at)))
    }

    pub(super) fn row(&self, at: usize) -> Item {
        let end = if self.is_folder(at) { "/" } else { "" };
        let start = if self.is_inline(at) { "mod " } else { "" };
        let name = format!("{start}{}{end}", self.label(at));
        let mut text = self.does(at);
        if self.fills_rows() && !self.is_folder(at) {
            // Eight names with no word say nothing.
            text = text
                .or_else(|| self.shows(at))
                .or_else(|| self.uses_words(at));
            text = text.or_else(|| self.used_by(at));
            text = text.or_else(|| self.extended_by(at));
        }
        let mut item = self.small(at, name, text);
        if !self.index.is_folder(at) {
            let description = self.part(at).description.as_ref();
            item.about = description.map(|own| own.summary.clone());
        }
        item
    }

    /// A row with the words that have room beside its name.
    pub(super) fn small(&self, at: usize, name: String, text: Option<String>) -> Item {
        let text = match self.joins {
            true => fitting(&name, text, self.is_crate),
            false => text,
        };
        row(self.index.name(at), name, text)
    }

    /// The words of a closed folder: `2 pages, 1 URL`, or its files.
    pub(super) fn holds(&self, at: usize) -> Option<String> {
        // A folder of route files has no other part in it.
        if let Some(urls) = self.names_urls(at) {
            return Some(urls);
        }
        let files = self.files_below(at);
        let pages = files.iter().flat_map(|&at| &self.part(at).pages);
        let pages = pages.filter(|page| page.label.starts_with('/')).count();
        let all = self.count_urls(at);
        // The page of the folder itself, as in the first picture.
        let own = self.index.children[at]
            .iter()
            .filter(|at| !self.is_folder(**at));
        let own: Vec<String> = own.flat_map(|&at| urls(self.part(at))).collect();
        if let [own] = own.as_slice() {
            return Some(match all - 1 {
                0 => own.clone(),
                more => format!("{own} · +{more} below"),
            });
        }
        let tables: BTreeSet<&String> = match all {
            0 => files
                .iter()
                .filter_map(|&at| match self.has_models() {
                    true => self.own_tables(at),
                    false => self.tables(at).filter(|_| self.joins),
                })
                .flat_map(BTreeMap::keys)
                .collect(),
            _ => BTreeSet::new(),
        };
        let words = [
            (pages, "page", "pages"),
            (all - pages, "URL", "URLs"),
            (tables.len(), "table", "tables"),
        ];
        let words: Vec<String> = words
            .iter()
            .filter(|(number, _, _)| *number > 0)
            .map(|(number, one, many)| count(*number, one, many))
            .collect();
        if !words.is_empty() {
            return Some(words.join(", "));
        }
        let files = self.file_count(at);
        // Each folder of the map has a file: a zero says that the map does
        // not know the number.
        (files > 0 || !self.joins).then(|| count(files, "file", "files"))
    }

    /// The files of a folder, also the ones with no part: a folder of
    /// templates says how many of each kind it has.
    fn file_count(&self, at: usize) -> usize {
        let kinds = (!self.index.is_folder(at)).then(|| self.part(at));
        let kinds = kinds.into_iter().flat_map(|part| &part.facts);
        let kinds = kinds.filter(|fact| fact.name == FactName::Files);
        let kinds = kinds.flat_map(|fact| fact.value.split(", "));
        let number = |kind: &str| kind.split(' ').next()?.parse::<usize>().ok();
        let own: usize = kinds.filter_map(number).sum();
        let below = self.index.children[at].iter();
        let below: usize = below.map(|&at| self.file_count(at)).sum();
        own + below + usize::from(self.has_code(at))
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
