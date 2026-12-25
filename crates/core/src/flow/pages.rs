//! The folder of the pages with its rows, and the folder of the files for the
//! browser (33c).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{FactName, Part, STATIC_FOLDER};

use super::texts::count;
use super::{Browser, Pages, folder_box};
use crate::folder_parts::files_value;
use crate::request::{Row, kinds_of_files};

/// The folder at the top with the most pages that a request shows, with the
/// folders and the files directly in it.
pub(super) fn pages(
    shown: &BTreeSet<&str>,
    files: &[&str],
    home: &str,
    source: &str,
) -> Option<Pages> {
    let above = if home == "." {
        String::new()
    } else {
        format!("{home}/")
    };
    let mut tops: BTreeMap<&str, usize> = BTreeMap::new();
    for path in shown {
        if let Some((top, _)) = path
            .strip_prefix(&above)
            .and_then(|own| own.split_once('/'))
        {
            *tops.entry(top).or_default() += 1;
        }
    }
    let (top, _) = tops
        .into_iter()
        .max_by_key(|(top, count)| (*count, Reverse(*top)))?;
    let path = format!("{above}{top}");
    if source == path || source.starts_with(&format!("{path}/")) {
        return None;
    }
    let mut rows: BTreeMap<(bool, String), usize> = BTreeMap::new();
    for file in files {
        let Some(rest) = file
            .strip_prefix(&path)
            .and_then(|rest| rest.strip_prefix('/'))
        else {
            continue;
        };
        let row = match rest.split_once('/') {
            Some((folder, _)) => (false, format!("{folder}/")),
            None => (true, rest.to_owned()),
        };
        *rows.entry(row).or_default() += 1;
    }
    let row = |((is_file, name), files): ((bool, String), usize)| Row {
        note: (!is_file).then(|| count(files, "file", "files")),
        name,
    };
    Some(Pages {
        name: format!("{top}/"),
        path,
        rows: rows.into_iter().map(row).collect(),
    })
}

/// The folders of the files for the browser: each folder at the top with a
/// static folder of the App, and the one with the most scripts and styles
/// that the pages load, which is the first. `taken` has the folders that are
/// open. When a static folder holds each file of it, this part is the box.
pub(super) fn for_browser(
    loaded: &BTreeSet<&str>,
    statics: &[&Part],
    files: &[&str],
    home: &str,
    taken: [Option<&str>; 2],
) -> Vec<Browser> {
    let is_free = |path: &str| {
        let inside = |upper: &str| path == upper || is_below(path, upper);
        taken.iter().flatten().all(|open| !inside(open))
    };
    // The top folder of a path, or of a folder beside the App.
    let top = |folder: &str| {
        let rest = below_home(folder, home).unwrap_or(folder);
        let first = rest.split('/').next().unwrap_or(rest).len();
        folder[..folder.len() - rest.len() + first].to_owned()
    };
    let mut tops: BTreeMap<String, usize> = BTreeMap::new();
    for folder in loaded.iter().filter_map(|path| folder_of(path)) {
        *tops.entry(top(folder)).or_default() += 1;
    }
    let most = tops
        .iter()
        .max_by_key(|(top, count)| (**count, Reverse(*top)));
    let mut wanted: BTreeSet<String> = most.map(|(top, _)| top.clone()).into_iter().collect();
    wanted.extend(statics.iter().map(|part| top(part.name.key())));
    let mut found = Vec::new();
    for top in wanted {
        let is_in = |part: &&&Part| part.name.key() == top || is_below(part.name.key(), &top);
        let mut own = statics.iter().filter(is_in);
        if !is_free(&top) {
            // The folder of the pages holds the static folder too.
            found.extend(own.map(|part| of_part(part, home, loaded)));
            continue;
        }
        let inside = files.iter().copied().filter(|path| is_below(path, &top));
        let inside: Vec<&str> = inside.collect();
        let holds_all = |part: &&&Part| inside.iter().all(|path| is_below(path, part.name.key()));
        if let Some(part) = own.find(holds_all) {
            found.push(of_part(part, home, loaded));
            continue;
        }
        let name = below_home(&top, home).unwrap_or(&top);
        found.push(Browser {
            part: folder_box(&top),
            name: format!("{name}/"),
            kind: STATIC_FOLDER.word.to_owned(),
            lines: vec![kinds(&files_value(&inside))],
            loads: loads(loaded, &top),
            path: top,
        });
    }
    found.sort_by_key(|own| Reverse(tops.get(&top(&own.path)).copied().unwrap_or(0)));
    found
}

fn folder_of(path: &str) -> Option<&str> {
    path.rsplit_once('/').map(|(folder, _)| folder)
}

fn is_below(path: &str, folder: &str) -> bool {
    let rest = path.strip_prefix(folder);
    rest.is_some_and(|rest| rest.starts_with('/'))
}

fn below_home<'p>(path: &'p str, home: &str) -> Option<&'p str> {
    if home == "." {
        return Some(path);
    }
    path.strip_prefix(home)?.strip_prefix('/')
}

/// The word of the line from the pages.
fn loads(loaded: &BTreeSet<&str>, folder: &str) -> Option<String> {
    let mut own = loaded
        .iter()
        .filter(|path| is_below(path, folder))
        .peekable();
    own.peek()?;
    let word = if own.any(|path| path.ends_with("js")) {
        "loads scripts"
    } else {
        "loads styles"
    };
    Some(word.to_owned())
}

/// The kinds of the files in one line of the least width, never cut:
/// `17 .js, 11 .css`, else `17 .js, 30 other`.
fn kinds(all: &str) -> String {
    const ROOM: usize = 25;
    let text = kinds_of_files(all);
    let number = |group: &str| group.split(' ').next()?.parse::<usize>().ok();
    match text.split_once(", ") {
        Some((first, rest)) if text.chars().count() > ROOM => {
            let other: usize = rest.split(", ").filter_map(number).sum();
            format!("{first}, {other} other")
        }
        _ => text,
    }
}

/// A static folder with the kinds of its files.
fn of_part(part: &Part, home: &str, loaded: &BTreeSet<&str>) -> Browser {
    let path = part.name.key();
    let facts = part.facts.iter();
    Browser {
        part: part.name.clone(),
        name: format!("{}/", below_home(path, home).unwrap_or(path)),
        kind: part.word.clone(),
        lines: facts
            .filter(|fact| fact.name == FactName::Files)
            .map(|fact| kinds(&fact.value))
            .collect(),
        loads: loads(loaded, path),
        path: path.to_owned(),
    }
}
