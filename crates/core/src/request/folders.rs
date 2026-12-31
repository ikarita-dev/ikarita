//! The frame of a folder that is its own routes: each folder and file in it as in the tree, with the URL that it answers beside its name.

use std::collections::BTreeMap;

use ikarita_model::{Interface, Part};

use super::changed::More;
use super::items::{Builder, is_folder};
use super::numbers::count;
use super::urls::path_of;
use super::{Item, Look, all_items};
use crate::levels::Index;

/// The rows that such a frame has more than another one: it is the whole
/// path from the way in to the page.
const MORE_ROWS: usize = 6;
const INDENT: i32 = 18;

/// The words of one row of the frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Leaf {
    /// How deep the row is below the frame.
    pub depth: u8,
    /// Its own URL, and the files beside it: `/repairs/[id] + actions.ts`.
    own: Option<String>,
    /// The same with what the closed row does not show: `+4 below`.
    closed: Option<String>,
    pages: usize,
    /// The only file with a URL in its folder: the row of the folder says it.
    is_alone: bool,
}

/// The URLs of a file: a page as it is, a route with its methods. A page
/// with no URL is a template: the route that shows it has the URL.
pub(super) fn urls(part: &Part) -> Vec<String> {
    let mut routes: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let entries = part.entry_points.iter();
    for entry in entries.filter(|entry| entry.interface == Interface::Rest) {
        let method = entry.label.split_once(' ').map_or("", |(method, _)| method);
        let own = routes.entry(path_of(&entry.label)).or_default();
        // Two branches of the code can register the same route.
        if method != "ANY" && !own.contains(&method) {
            own.push(method);
        }
    }
    let pages = part.pages.iter().map(|page| page.label.clone());
    let pages = pages.filter(|page| page.starts_with('/'));
    let routes = routes.into_iter().map(|(path, methods)| {
        let words: Vec<&str> = methods.into_iter().chain([path]).collect();
        words.join(" ")
    });
    pages.chain(routes).collect()
}

impl Builder<'_, '_> {
    /// The rows of the frame, each one with the rows in it.
    pub(super) fn leaves(&self, at: usize, depth: u8) -> Vec<Item> {
        let mut items = self.items(at);
        for item in &mut items {
            let Some(at) = self.now.find(&item.part).filter(|_| !item.removed) else {
                continue;
            };
            item.look = Look::Small;
            item.items = self.leaves(at, depth + 1);
            item.leaf = Some(self.leaf(at, item, depth));
        }
        let is_answer = |item: &Item| !item.name.ends_with('/') && item.url_count() > 0;
        if items.iter().filter(|item| is_answer(item)).count() == 1 {
            for item in items.iter_mut().filter(|item| is_answer(item)) {
                if let Some(leaf) = &mut item.leaf {
                    leaf.is_alone = true;
                }
            }
        }
        // A folder first, then the pages directly in it; the files with no
        // URL are last.
        items.sort_by_key(|item| !item.name.ends_with('/') && item.url_count() == 0);
        items
    }

    fn leaf(&self, at: usize, item: &Item, depth: u8) -> Leaf {
        let part = self.now.part(at);
        let holds = item.name.ends_with('/');
        let files: Vec<&Part> = if holds {
            let children = self.now.children[at].iter().map(|&at| self.now.part(at));
            children
                .filter(|own| own.span.is_none() && !is_folder(own))
                .collect()
        } else {
            vec![part]
        };
        let (answers, others): (Vec<&Part>, Vec<&Part>) =
            files.into_iter().partition(|own| !urls(own).is_empty());
        let in_browser = answers.iter().any(|own| own.runs_in_browser());
        let own: Vec<String> = answers.iter().flat_map(|own| urls(own)).collect();
        // The folder of files that are pages has no URL of its own.
        let one = answers.len() == 1;
        let mut words: Vec<String> = Vec::new();
        if one {
            words.push(own[0].clone());
        }
        if in_browser && one {
            words.push("browser".to_owned());
        }
        if holds && one {
            match others.as_slice() {
                [] => {}
                [other] => words.push(format!("+ {}", other.label)),
                more => words.push(format!("+ {} files", more.len())),
            }
        }
        let own_text = (!words.is_empty()).then(|| words.join(" · "));
        let below: Vec<&Part> = self
            .below(at)
            .into_iter()
            .map(|at| self.now.part(at))
            .collect();
        let pages: usize = below.iter().map(|own| own.pages.len()).sum();
        let routes: usize = below
            .iter()
            .filter(|own| own.pages.is_empty())
            .map(|own| urls(own).len())
            .sum();
        let hidden = (pages + routes).saturating_sub(usize::from(one));
        let closed = if !holds || hidden == 0 {
            own_text.clone()
        } else if one {
            Some(format!("{} · +{hidden} below", own[0]))
        } else {
            let pages = (pages > 0).then(|| count(pages, "page", "pages"));
            let routes = (routes > 0).then(|| count(routes, "URL", "URLs"));
            Some(
                [pages, routes]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(", "),
            )
        };
        Leaf {
            depth,
            own: own_text,
            closed,
            pages: below.iter().chain([&part]).map(|own| own.pages.len()).sum(),
            is_alone: false,
        }
    }
}

impl Item {
    /// The space before a row of the frame, by its depth.
    pub(super) fn indent(&self) -> i32 {
        self.leaf
            .as_ref()
            .map_or(0, |leaf| i32::from(leaf.depth) * INDENT)
    }

    fn url_count(&self) -> usize {
        self.leaf
            .as_ref()
            .map_or(0, |leaf| usize::from(leaf.closed.is_some()))
    }
}

/// Opens the folders of the frame while it has room, level by level, the ones
/// with the most pages first; each folder with its own depth.
pub(super) fn open(items: &mut Vec<Item>, most: usize) -> More {
    let most = most + MORE_ROWS;
    let mut more = More::default();
    // The files with no URL leave first.
    let with = |item: &Item| item.url_count() > 0 || item.removed;
    let folders = items.iter().filter(|item| with(item)).count();
    if items.len() > most {
        let keep = folders.clamp(1, most);
        items.sort_by_key(|item| !with(item));
        more.count = items.len() - keep;
        items.truncate(keep);
    }
    let room = most;
    let mut depth = 0;
    loop {
        let mut order: Vec<(usize, usize)> = items
            .iter()
            .enumerate()
            .filter_map(|(at, item)| Some((at, item.leaf.as_ref()?)))
            .filter(|(at, leaf)| leaf.depth == depth && items[*at].opens())
            .map(|(at, leaf)| (at, leaf.pages))
            .collect();
        if order.is_empty() {
            break;
        }
        order.sort_by_key(|(at, pages)| (std::cmp::Reverse(*pages), *at));
        let mut used = items.len();
        let mut chosen = Vec::new();
        for (at, _) in order {
            let rows = items[at].items.iter().filter(|item| item.shows()).count();
            if used + rows <= room {
                used += rows;
                chosen.push(at);
            }
        }
        chosen.sort_unstable();
        for at in chosen.into_iter().rev() {
            let inside = std::mem::take(&mut items[at].items);
            let leaf = items[at].leaf.as_mut();
            if let Some(leaf) = leaf {
                leaf.closed = leaf.own.clone();
            }
            let inside: Vec<Item> = inside.into_iter().filter(Item::shows).collect();
            items.splice(at + 1..at + 1, inside);
        }
        depth += 1;
    }
    for item in items {
        item.items.clear();
        item.text = item.leaf.as_ref().and_then(|leaf| leaf.closed.clone());
    }
    more
}

impl Item {
    /// A row inside another one: a folder with a URL below it, or a file that
    /// is a page of its own and not the page of its folder.
    fn shows(&self) -> bool {
        let is_alone = self.leaf.as_ref().is_some_and(|leaf| leaf.is_alone);
        self.url_count() > 0 && !is_alone
    }

    fn opens(&self) -> bool {
        self.items.iter().any(Item::shows)
    }
}

/// The box of a folder at the top that calls an outside service, or that reads
/// a content folder: in an App whose folders are its routes, no other folder says
/// where the data goes.
pub(super) fn show_callers(items: &mut [Item], index: &Index) {
    if !all_items(items).iter().any(|item| item.whole) {
        return;
    }
    show(items, index);
}

fn show(items: &mut [Item], index: &Index) {
    let has_whole = items.iter().any(|item| item.whole);
    for item in items {
        if has_whole && item.look == Look::Small && item.calls && item.name.ends_with('/') {
            item.look = Look::Large;
            let below = index
                .find(&item.part)
                .map_or(0, |at| files_below(index, at));
            item.text = Some(count(below, "file", "files"));
        } else if !item.whole {
            show(&mut item.items, index);
        }
    }
}

fn files_below(index: &Index, at: usize) -> usize {
    let children = index.children[at].iter();
    children
        .map(|&at| match is_folder(index.part(at)) {
            true => files_below(index, at),
            false => 1,
        })
        .sum()
}
