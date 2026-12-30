//! What only a module has (33e, "The picture"): its code is in the folder of
//! its manifest and in several folders below, with no `src/`.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use ikarita_model::{Map, Part, Role, Stop};

use super::Pages;
use super::asks::Graph;
use super::boxes::Child;
use super::pages::rows;
use super::source::{Source, inside, joined};
use crate::tree::TreeFacts;

pub(super) fn ending_of(path: &str) -> &str {
    let file = path.rsplit_once('/').map_or(path, |(_, file)| file);
    file.rsplit_once('.').map_or("", |(_, ending)| ending)
}

/// The folders of the other Apps below the folder of an App.
pub(super) fn other_apps<'a>(map: &Map, listed: &'a TreeFacts, home: &str) -> Vec<&'a str> {
    let apps = map.parts.iter().filter(|part| part.role == Role::App);
    let folders = apps.filter_map(|part| listed.folders.get(&part.name));
    folders
        .map(String::as_str)
        .filter(|folder| *folder != home && *folder != "." && inside(home, folder).is_some())
        .collect()
}

/// The name of the frame of a module, by the kind of its parts: `Go packages`.
/// With several kinds, only the plain word is true for all: `Python files`.
pub(super) fn frame_name<'a>(parts: impl Iterator<Item = &'a Part>) -> String {
    let parts = parts.filter(|part| part.role == Role::Inside && !part.is_folder_part());
    let words: BTreeSet<&str> = parts.map(|part| &*part.word).collect();
    let plain = || words.iter().find(|word| word.ends_with(" file"));
    let word = match words.first() {
        Some(word) if words.len() == 1 => Some(word),
        _ => plain(),
    };
    word.map_or_else(|| "code".to_owned(), |word| format!("{word}s"))
}

/// The files of one package use each other with no import, so the steps say
/// it.
pub(super) fn add_users(
    children: &mut BTreeMap<String, Child>,
    graph: &Graph,
    reached: &HashSet<&Stop>,
    source: &Source,
) {
    for (from, to) in graph.steps().filter(|(from, _)| reached.contains(from)) {
        let own = source.child(&from.path).zip(source.child(&to.path));
        if let Some((from, to)) = own.filter(|(from, to)| from != to)
            && let Some(child) = children.get_mut(&to)
        {
            child.users.insert(from);
        }
    }
}

/// The folders at the top that the picture shows, so they have no quiet box:
/// each file of it is in a box, or it has a box with code and most of its
/// files are in one.
pub(super) fn held<'a>(
    files: impl Iterator<Item = &'a str>,
    home: &str,
    boxes: impl Iterator<Item = &'a String>,
    is_drawn: impl Fn(&str) -> bool,
) -> BTreeSet<String> {
    let mut tops: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for path in files {
        if let Some((top, _)) = inside(home, path).and_then(|rest| rest.split_once('/')) {
            let own = tops.entry(top).or_default();
            own.0 += 1;
            own.1 += usize::from(is_drawn(path));
        }
    }
    let boxes: BTreeSet<&str> = boxes.map(String::as_str).collect();
    let has_box = |top: &str| {
        let mut boxes = boxes.iter();
        boxes.any(|name| name.split_once('/').is_some_and(|(first, _)| first == top))
    };
    tops.into_iter()
        .filter(|(top, (all, drawn))| {
            all == drawn
                || boxes.contains(format!("{top}/").as_str())
                || (has_box(top) && drawn * 2 >= *all)
        })
        .map(|(top, _)| top.to_owned())
        .collect()
}

/// The same for a module, whose pages can be deep: `web/templates/` beside
/// `web/static/`. `boxes` are the folders with a box.
pub(super) fn pages_of_module(
    shown: &BTreeSet<&str>,
    files: &[&str],
    home: &str,
    boxes: &[String],
) -> Option<Pages> {
    let is_taken = |path: &str| {
        let mut boxes = boxes.iter();
        boxes.any(|own| own == path || inside(path, own).is_some())
    };
    let mut front = vec![home.to_owned()];
    while let Some(folder) = front.pop() {
        let mut below: BTreeMap<&str, usize> = BTreeMap::new();
        for path in shown {
            if let Some((next, _)) = inside(&folder, path).and_then(|rest| rest.split_once('/')) {
                *below.entry(next).or_default() += 1;
            }
        }
        // A folder with code and with most of its pages says it itself.
        let direct = shown
            .iter()
            .filter(|path| inside(&folder, path).is_some_and(|rest| !rest.contains('/')));
        let direct = direct.count();
        below.retain(|_, count| *count > direct);
        // The folder with the most pages first.
        let mut below: Vec<(usize, &str)> = below.into_iter().map(|(a, b)| (b, a)).collect();
        below.sort_by_key(|(count, name)| (*count, std::cmp::Reverse(*name)));
        for (_, next) in below {
            front.push(joined(&folder, next));
        }
        let Some(path) = front.last().filter(|path| !is_taken(path)) else {
            continue;
        };
        return Some(Pages {
            name: format!("{}/", inside(home, path).unwrap_or(path)),
            rows: rows(files, path),
            path: path.clone(),
        });
    }
    None
}
