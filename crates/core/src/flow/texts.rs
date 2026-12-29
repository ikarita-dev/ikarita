//! The words on the boxes of a flow (33c, "The form").

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::RouteStart;

use super::source::inside;

/// The characters of one line of a large box.
pub(super) const ROOM: usize = 31;
/// The characters of the kind word and the words `for ...` beside it.
const HEAD_ROOM: usize = 29;

pub(super) fn count(number: usize, one: &str, many: &str) -> String {
    format!("{number} {}", if number == 1 { one } else { many })
}

/// The words beside a number of URLs when the reader knows that it does not
/// read each route of the App.
pub(crate) const NOT_READ: &str = "more are not read";

/// The URLs of some starts, with the number of the files that have them.
fn urls_of(starts: &[&RouteStart]) -> (String, String) {
    // `/` of two programs is two URLs, as on their two boxes.
    let paths = starts
        .iter()
        .map(|own| (own.way_in.as_str(), path_of(&own.label)));
    let paths: BTreeSet<(&str, &str)> = paths.collect();
    let files: BTreeSet<&str> = starts.iter().map(|own| own.place.path.as_str()).collect();
    (
        count(paths.len(), "URL", "URLs"),
        count(files.len(), "file", "files"),
    )
}

/// The first line of the box of the routes: only the URLs that it joins.
pub(super) fn way_line(starts: &[&RouteStart], has_gap: bool) -> String {
    let (urls, files) = urls_of(starts);
    if has_gap {
        format!("{urls} · {NOT_READ}")
    } else {
        format!("{urls} in {files}")
    }
}

/// The counts of the line at the bottom.
pub(super) fn summary(
    starts: &[&RouteStart],
    has_gap: bool,
    tables: usize,
    unread: &BTreeSet<&String>,
    pages: usize,
) -> Vec<String> {
    let (urls, files) = urls_of(starts);
    let mut summary = vec![format!("{urls} in {files}")];
    if has_gap {
        summary.push(NOT_READ.to_owned());
    }
    if tables > 0 {
        summary.push(format!(
            "a request can reach {}",
            count(tables, "table", "tables")
        ));
    }
    summary.extend(unread.iter().map(|own| (*own).clone()));
    if pages > 0 {
        summary.push(format!("{} shown", count(pages, "page", "pages")));
    }
    summary
}

/// What the SQL of the requests does.
pub(super) fn store_word(reads: bool, writes: bool) -> Option<&'static str> {
    match (reads, writes) {
        (true, true) => Some("reads and writes"),
        (true, false) => Some("reads"),
        (false, true) => Some("writes"),
        (false, false) => None,
    }
}

/// The words of the folders at the top: which boxes ask their files.
pub(super) fn tops<'a>(
    asked: impl Iterator<Item = (&'a str, String)>,
    home: &str,
) -> BTreeMap<String, String> {
    let mut tops: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for (path, from) in asked {
        if let Some((top, _)) = inside(home, path).and_then(|own| own.split_once('/')) {
            tops.entry(top).or_default().insert(from);
        }
    }
    let words = |(top, from): (&str, BTreeSet<String>)| (top.to_owned(), for_whom(&from, 28));
    tops.into_iter().map(words).collect()
}

/// The path of a route: its label with no method.
pub(crate) fn path_of(label: &str) -> &str {
    label.split_once(' ').map_or(label, |(_, path)| path)
}

/// The most frequent starts of the URLs: `/users, /contacts, …`.
pub(crate) fn url_starts(urls: &BTreeSet<&str>, room: usize) -> Option<String> {
    let mut starts: BTreeMap<&str, usize> = BTreeMap::new();
    for url in urls.iter().filter(|url| **url != "/*") {
        let mut slashes = url.match_indices('/').map(|(at, _)| at);
        let end = slashes.find(|at| *at > 0).unwrap_or(url.len());
        *starts.entry(&url[..end]).or_default() += 1;
    }
    let mut starts: Vec<(&str, usize)> = starts.into_iter().collect();
    starts.sort_by_key(|(start, count)| (std::cmp::Reverse(*count), start.contains('.'), *start));
    let names: Vec<&str> = starts.iter().map(|(start, _)| *start).collect();
    names_in(&names, room)
}

/// The first names of a list: `build, cdn, database …`.
pub(crate) fn first_names(names: &BTreeSet<&str>, room: usize) -> Option<String> {
    names_in(&names.iter().copied().collect::<Vec<&str>>(), room)
}

fn names_in(names: &[&str], room: usize) -> Option<String> {
    let end = |left| if left == 0 { "" } else { " …" }.to_owned();
    fit(("", room), names, names.len(), end)
}

/// The first of these names that fit in one line, at most three; the end
/// says that there are more. Never a cut name.
fn fit(
    (before, room): (&str, usize),
    names: &[&str],
    all: usize,
    end: impl Fn(usize) -> String,
) -> Option<String> {
    (1..=names.len().min(3)).rev().find_map(|shown| {
        let text = format!("{before}{}{}", names[..shown].join(", "), end(all - shown));
        (text.chars().count() <= room).then_some(text)
    })
}

/// The main tables: the ones that this folder asks more than each other
/// folder does (33c).
pub(super) fn main_tables(
    before: &str,
    own: &BTreeMap<&str, usize>,
    most: &BTreeMap<&str, usize>,
) -> Option<String> {
    let mut tables: Vec<(&str, usize)> = own.iter().map(|(name, count)| (*name, *count)).collect();
    tables.sort_by_key(|(name, count)| (std::cmp::Reverse(*count), *name));
    let main = |(name, count): &&(&str, usize)| most.get(name).is_none_or(|most| count >= most);
    let names: Vec<&str> = tables.iter().filter(main).map(|(name, _)| *name).collect();
    fit((before, ROOM), &names, own.len(), |left| {
        if left == 0 {
            String::new()
        } else {
            format!(" +{left}")
        }
    })
}

/// The first names of a list of tables: `bikes, repairs, customers +4`.
pub(crate) fn main_tables_of(tables: &[String]) -> Option<String> {
    let names: Vec<&str> = tables.iter().map(String::as_str).collect();
    fit(("", ROOM), &names, names.len(), |left| match left {
        0 => String::new(),
        left => format!(" +{left}"),
    })
}

/// `for orders/`, `for orders/, billing/`, or the number of three or more:
/// `for 5 folders` (D834). `room` is for the kind word beside it.
pub(super) fn for_whom(names: &BTreeSet<String>, room: usize) -> String {
    let all: Vec<&str> = names.iter().map(String::as_str).collect();
    let text = format!("for {}", all.join(", "));
    if all.len() <= 2 && text.chars().count() <= room {
        return text;
    }
    let folders = all.iter().filter(|name| name.ends_with('/')).count();
    let (one, many) = match (folders, all.len() - folders) {
        (_, 0) => ("folder", "folders"),
        (0, _) => ("file", "files"),
        _ => ("part", "parts"),
    };
    format!("for {}", count(all.len(), one, many))
}

/// The same beside a kind word.
pub(super) fn aside(names: &BTreeSet<String>, kind: &str) -> String {
    for_whom(names, HEAD_ROOM.saturating_sub(kind.chars().count()))
}
