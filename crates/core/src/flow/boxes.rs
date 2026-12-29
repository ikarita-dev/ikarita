//! The boxes of `src/` (33c): the column of each folder and file from what a
//! request reaches in it, and its words. No list of names says what is a
//! helper (D832).

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Interface, Map, Output, Part, StableName};

use super::source::{OTHERS, inside, joined};
use super::texts::{ROOM, aside, count, main_tables, url_starts};
use super::ways::Way;
use super::{Column, FlowBox, folder_box};

/// The part with this name.
pub(super) fn part<'a>(map: &'a Map, name: &StableName) -> Option<&'a Part> {
    let at = map.parts.binary_search_by(|part| part.name.cmp(name));
    at.ok().map(|at| &map.parts[at])
}

/// What one folder or file directly in `src/` holds.
#[derive(Default)]
pub(super) struct Child<'a> {
    /// The module of the folder or the file itself.
    pub part: Option<&'a Part>,
    /// The files of code in it.
    pub files: usize,
    pub urls: BTreeSet<&'a str>,
    /// How many texts of it name each table, with a request.
    pub tables: BTreeMap<&'a str, usize>,
    pub pages: BTreeSet<&'a str>,
    pub reached: bool,
    /// The other ones with a relation to it.
    pub users: BTreeSet<String>,
    /// Each outside service that it calls, and whether it sends e-mails.
    pub services: BTreeSet<(&'a str, bool)>,
    is_command: bool,
    /// True for the folder of a program: `cmd/shop/`.
    is_program: bool,
}

impl<'a> Child<'a> {
    /// A part whose code is in this folder or file.
    pub(super) fn see(&mut self, part: &'a Part, source: &str, name: &str) {
        let mut entries = part.entry_points.iter();
        self.is_command |= entries.any(|own| own.interface == Interface::Cli);
        self.is_program |= self
            .part
            .is_some_and(|own| own.outputs.contains(&Output::Binary));
        let rest = inside(source, &part.code.path).unwrap_or_default();
        let stem = name.strip_suffix('/').unwrap_or(name);
        // `orders.rs` or `orders/mod.rs`: at most one file below.
        let depth = rest.matches('/').count();
        let is_module = rest == name
            || (depth == 0 && rest.starts_with(stem))
            || (depth == 1 && rest.ends_with("/mod.rs"));
        // The place of a folder can be its first file: that file has its own part.
        let is_file = |own: &Part| own.name.key() == own.code.path;
        if is_module && part.span.is_none() && !self.part.is_some_and(is_file) {
            self.part = Some(part);
        }
    }
}

/// The file that starts the program or the library: it uses each part, so
/// it is no user of a helper.
fn root_word(name: &str, child: Option<&Child>) -> Option<&'static str> {
    // A program with the code of a URL is a part of the path.
    if child.is_some_and(|child| child.is_program && child.urls.is_empty()) {
        return Some("program");
    }
    match name.split('.').next() {
        Some("main") => Some("program"),
        Some("lib") => Some("library"),
        _ => (name == "bin/").then_some("programs"),
    }
}

fn is_root(children: &BTreeMap<String, Child>, name: &str) -> bool {
    root_word(name, children.get(name)).is_some()
}

fn is_way(ways: &[Way], name: &str) -> bool {
    ways.iter().any(|way| way.name == name)
}

/// The ones that a request passes, or that such a one uses.
fn touched<'c>(children: &'c BTreeMap<String, Child>, ways: &[Way]) -> BTreeSet<&'c str> {
    let mut found: BTreeSet<&str> = BTreeSet::new();
    let own = children
        .iter()
        .filter(|(name, child)| child.reached || !child.urls.is_empty() || is_way(ways, name));
    found.extend(own.map(|(name, _)| name.as_str()));
    loop {
        let more: Vec<&str> = children
            .iter()
            .filter(|(name, child)| {
                !found.contains(name.as_str())
                    && child
                        .users
                        .iter()
                        .any(|user| found.contains(user.as_str()) && !is_root(children, user))
            })
            .map(|(name, _)| name.as_str())
            .collect();
        if more.is_empty() {
            return found;
        }
        found.extend(more);
    }
}

/// The box of a module whose files are in several boxes.
pub(super) fn first_file(children: &BTreeMap<String, Child>, way_in: &str) -> Option<String> {
    let own = [OTHERS, way_in].into_iter();
    let mut own = own.chain(children.keys().map(String::as_str));
    let own = own.find(|name| !name.ends_with('/') && children.contains_key(*name));
    own.map(str::to_owned)
}

pub(super) fn boxes(
    children: &BTreeMap<String, Child>,
    source: &str,
    ways: &[Way],
) -> BTreeMap<String, FlowBox> {
    // The most that one folder asks each table.
    let mut most: BTreeMap<&str, usize> = BTreeMap::new();
    for (table, count) in children.values().flat_map(|child| &child.tables) {
        let own = most.entry(table).or_default();
        *own = (*own).max(*count);
    }
    let touched = touched(children, ways);
    let made = children.iter().map(|(name, child)| {
        let asks =
            !child.tables.is_empty() || !child.pages.is_empty() || !child.services.is_empty();
        let column = if is_way(ways, name) {
            Column::WayIn
        } else if !child.urls.is_empty() {
            Column::Answers
        } else if child.reached && asks {
            Column::Asked
        } else {
            Column::Helper
        };
        let part = child.part.map_or_else(
            || match name.strip_suffix('/') {
                Some(folder) => folder_box(&joined(source, folder)),
                None => StableName::from_text(&format!("file:{}", joined(source, name))),
            },
            |part| part.name.clone(),
        );
        let item = FlowBox {
            part,
            name: name.clone(),
            column,
            urls: child.urls.len(),
            kind: kind(child, column),
            aside: None,
            lines: lines(child, column, &most),
            small: small(children, name, column, touched.contains(name.as_str())),
            calls: !child.services.is_empty() && column != Column::Helper,
            removed: false,
        };
        (name.clone(), item)
    });
    made.collect()
}

fn kind(child: &Child, column: Column) -> String {
    match column {
        Column::WayIn => "routes".to_owned(),
        Column::Answers if child.urls.iter().all(|url| *url == "/*") => "other URLs".to_owned(),
        Column::Answers => count(child.urls.len(), "URL", "URLs"),
        _ if !child.tables.is_empty() => count(child.tables.len(), "table", "tables"),
        _ if child.services.iter().any(|(_, mail)| *mail) => "e-mails".to_owned(),
        _ if !child.services.is_empty() => count(child.services.len(), "service", "services"),
        _ => count(child.pages.len(), "page", "pages"),
    }
}

/// The lines of a large box, the most useful first.
fn lines(child: &Child, column: Column, most: &BTreeMap<&str, usize>) -> Vec<String> {
    let mut lines = Vec::new();
    let number = count(child.tables.len(), "table", "tables");
    let pages = (!child.pages.is_empty()).then(|| count(child.pages.len(), "page", "pages"));
    if column == Column::Asked {
        lines.extend(main_tables("", &child.tables, most));
        if child.tables.is_empty() {
            lines.extend(
                child
                    .services
                    .iter()
                    .find(|(_, mail)| !mail)
                    .map(|(name, _)| format!("asks {name}")),
            );
        }
    } else {
        lines.extend(url_starts(&child.urls, ROOM));
        if let Some(main) = main_tables(&format!("{number}: "), &child.tables, most) {
            lines.push(main);
        } else if !child.tables.is_empty() {
            // Another folder asks each of its tables more.
            lines.push(pages.map_or(number.clone(), |pages| format!("{number}, shows {pages}")));
            return lines;
        }
    }
    // The kind says the number of the pages when nothing else is in the box.
    let is_said = column == Column::Asked && child.tables.is_empty() && child.services.is_empty();
    lines.extend(
        pages
            .filter(|_| !is_said)
            .map(|pages| format!("shows {pages}")),
    );
    lines
}

fn small(children: &BTreeMap<String, Child>, name: &str, column: Column, touched: bool) -> String {
    let child = &children[name];
    match column {
        Column::Answers if !child.tables.is_empty() => {
            format!(
                "{}, {}",
                kind(child, column),
                count(child.tables.len(), "table", "tables")
            )
        }
        Column::Helper if name == OTHERS => count(child.files, "file", "files"),
        Column::Helper => match root_word(name, Some(child)) {
            Some(word) => word.to_owned(),
            None if touched => {
                let users = child.users.iter().filter(|user| !is_root(children, user));
                users.count().max(1).to_string()
            }
            None if child.is_command => "command".to_owned(),
            None => "no request".to_owned(),
        },
        _ => kind(child, column),
    }
}

/// Names the folders that ask each box of the third column (D834).
pub(super) fn name_askers(
    boxes: &mut BTreeMap<String, FlowBox>,
    asks: &BTreeSet<(String, String)>,
) {
    // `for api/` for `internal/api/`, when no other box has this last name.
    let last = |name: &str| {
        let end = name.trim_end_matches('/');
        name[end.rfind('/').map_or(0, |at| at + 1)..].to_owned()
    };
    let mut times: BTreeMap<String, usize> = BTreeMap::new();
    for name in boxes.keys() {
        *times.entry(last(name)).or_default() += 1;
    }
    for (name, item) in boxes
        .iter_mut()
        .filter(|(_, item)| item.column == Column::Asked)
    {
        let askers: BTreeSet<String> = asks
            .iter()
            .filter(|(_, to)| to == name)
            .map(|(from, _)| {
                let short = last(from);
                if times[&short] == 1 {
                    short
                } else {
                    from.clone()
                }
            })
            .collect();
        if !askers.is_empty() {
            item.aside = Some(aside(&askers, &item.kind));
        }
    }
}
