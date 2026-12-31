//! The open folder of the helpers in an App whose folders are its routes: when a closed folder such as `lib/` hides the way from the sign-in to a service, its frame shows the files of that way, then the files that ask a service.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{Map, Part, Relation, Role, StableName};

use super::changed::More;
use super::items::is_folder;
use super::lines::{Boxes, Pairs};
use super::{Item, LineLook, Look, all_items};
use crate::levels::Index;
use crate::reach::Onward;

mod access;
mod below;
mod files;
mod made;
mod routes;
mod types;
mod ways;
mod words;

pub use access::Access;
pub(super) use below::{Below, height};
use files::Files;
pub(crate) use made::work;
pub(super) use routes::on_lines;
pub(crate) use types::{names_type, type_lines};

/// The most rows of such a frame, and the most lines between them.
pub(super) const ROWS: usize = 8;
pub(super) const LINES: usize = 6;

/// What the readers say about the work of each file, by its path; never in
/// the map data.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// The files that set up a sign-in library.
    pub sign_ins: BTreeSet<String>,
    /// The number of the exported functions of a file that reach another one.
    pub functions: BTreeMap<(String, String), usize>,
    /// The tables that each file asks, the most asked first.
    pub tables: BTreeMap<String, Vec<String>>,
    /// The tables that each file reads and writes itself (33i).
    pub asked: BTreeMap<String, BTreeMap<String, Access>>,
    /// The tables that each class of a model stands for (33f): this does not
    /// say which code reads or writes them.
    pub models: BTreeMap<String, BTreeMap<String, Access>>,
    /// The files that a request passes from one to the next (33i).
    pub steps: BTreeMap<String, BTreeSet<String>>,
    /// The files that only say which tables there are, with their number.
    pub schemas: BTreeMap<String, usize>,
    /// The lines where a file only names a type of the database code: it asks
    /// nothing.
    pub only_types: BTreeSet<(String, Option<u32>)>,
    /// The number of the tables of each App.
    pub counts: BTreeMap<StableName, usize>,
    /// The Apps with routes that their reader does not read.
    pub gaps: BTreeSet<StableName>,
    /// The files with a route that their reader sees and does not read.
    pub unread_routes: BTreeSet<String>,
    /// The parts that only help the tests.
    pub test_helpers: BTreeSet<StableName>,
    /// What each file asks through the ones after it (33i).
    pub onward: Onward,
    /// Where the requests come in, and the files that they pass (33c).
    pub requests: ways::Requests,
}

/// The stacks that had the picture of 33i first: their pictures stay as they
/// are.
const FIRST_STACKS: [&str; 3] = ["Next.js app", "Rails app", "Rails engine"];
/// The PHP stacks with fixed folders, whose reader says who shows a page and
/// which tables there are.
pub(super) const PHP_STACKS: [&str; 2] = ["CakePHP app", "Laravel app"];

impl Work {
    /// True for an App whose folders have the picture of 33i.
    pub(super) fn opens(&self, app: &Part) -> bool {
        FIRST_STACKS.contains(&app.word.as_str()) || PHP_STACKS.contains(&app.word.as_str())
    }

    /// True for an App whose large folders have joined lines and short words.
    pub(super) fn joins(&self, app: &Part) -> bool {
        !FIRST_STACKS.contains(&app.word.as_str())
    }

    /// True for an App whose controllers use many folders of `app/`: the ones
    /// that ask the data come first. In CakePHP the pages of a controller are
    /// near the top, and its tables are in one folder.
    pub(super) fn has_data_first(&self, app: &Part) -> bool {
        app.word == "Laravel app"
    }

    /// True for a relation to a database whose code only names a type of it,
    /// for example an entity: the file asks nothing.
    pub(super) fn is_type(&self, own: &Relation) -> bool {
        !self.only_types.is_empty()
            && !own.found.is_empty()
            && own
                .found
                .iter()
                .all(|own| names_type(&self.only_types, own))
    }

    /// True when no request goes from one file to the other: the code only
    /// names a type or the schema. A file with no step at all is not known.
    pub(super) fn only_names(&self, from: &str, to: &str) -> bool {
        let steps = self.steps.get(from);
        self.schemas.contains_key(to) || steps.is_some_and(|own| !own.contains(to))
    }
}

/// One line between two rows, with its word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowLine {
    pub from: StableName,
    pub to: StableName,
    pub word: Option<String>,
}

/// What such a frame has more than another one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Opened {
    pub lines: Vec<RowLine>,
    /// The files of the folder with no row.
    pub rest: Vec<StableName>,
}

impl Opened {
    /// True when the picture has a line between two rows that are neighbours.
    pub(super) fn joins(&self, a: &Item, b: &Item) -> bool {
        let is_line = |from: &Item, to: &Item| {
            let mut lines = self.lines.iter();
            lines.any(|line| line.from == from.part && line.to == to.part)
        };
        is_line(a, b) || is_line(b, a)
    }

    /// The lines that pass beside a row.
    pub(super) fn beside(&self, items: &[Item]) -> usize {
        let pairs = items.windows(2);
        let next = pairs.filter(|pair| self.joins(&pair[0], &pair[1])).count();
        self.lines.len().saturating_sub(next)
    }
}

/// Opens the one closed folder that hides a way from the sign-in to a
/// service, or else the most files that ask one. False when it opens none.
pub(super) fn open(items: &mut [Item], index: &Index, work: &Work) -> bool {
    let closed = |item: &&Item| {
        let is_folder = item.look == Look::Large && item.name.ends_with('/');
        // The folder that asks the database is one of the helpers too.
        let mut stations = item.stations.iter();
        is_folder
            && item.calls
            && !item.removed
            && stations.all(|own| *own == ikarita_model::Station::Data)
    };
    if !all_items(items).iter().any(|item| item.whole) {
        return false;
    }
    let found = all_items(items)
        .into_iter()
        .filter(closed)
        .filter_map(|item| {
            let relations = index.map.relations.iter();
            let files = Files::new(index, index.find(&item.part)?, work, relations);
            Some((files.weight()?, Reverse(&item.part), files))
        });
    let Some((_, Reverse(part), files)) = found.max_by_key(|(weight, name, _)| (*weight, *name))
    else {
        return false;
    };
    let part = part.clone();
    let (rows, opened) = files.rows();
    if let Some(item) = item_of(items, &part) {
        item.look = Look::Frame;
        item.text = None;
        item.items = rows;
        item.more = More {
            count: opened.rest.len(),
            changed: 0,
        };
        item.opened = Some(opened);
    }
    true
}

/// The rows of a folder when it is the open one of the helpers: none when it
/// hides no way to a service.
pub(super) fn rows_of<'a>(
    index: &'a Index<'a>,
    at: usize,
    work: &'a Work,
    relations: impl Iterator<Item = &'a Relation>,
) -> Vec<Item> {
    let files = Files::new(index, at, work, relations);
    match files.weight() {
        Some(_) => files.rows().0,
        None => Vec::new(),
    }
}

/// The rows of the open folder of a picture.
pub(super) fn rows(items: &[Item]) -> BTreeSet<StableName> {
    let all = all_items(items).into_iter();
    let opened = all.filter(|item| item.opened.is_some());
    opened
        .flat_map(|item| &item.items)
        .map(|item| item.part.clone())
        .collect()
}

fn item_of<'a>(items: &'a mut [Item], name: &StableName) -> Option<&'a mut Item> {
    for item in items {
        if item.part == *name {
            return Some(item);
        }
        if let Some(found) = item_of(&mut item.items, name) {
            return Some(found);
        }
    }
    None
}

/// The lines of the rows: from one to the next on the way, and to the
/// services. The line of the frame says only what no row says.
pub(super) fn show_lines(boxes: &Boxes, map: &Map, pairs: &Pairs, looks: &mut [LineLook]) {
    let frame = boxes.items.values().find(|item| item.opened.is_some());
    let Some((frame, opened)) = frame.and_then(|item| Some((item, item.opened.as_ref()?))) else {
        return;
    };
    let is_row = |name: &StableName| frame.items.iter().any(|item| item.part == *name);
    let is_service = |name: &StableName| {
        let part = super::data::find(map, name);
        !boxes.items.contains_key(name) && part.is_some_and(|part| part.role == Role::Outside)
    };
    let mut said: BTreeSet<&StableName> = BTreeSet::new();
    let lines: HashMap<(&StableName, &StableName), &RowLine> = opened
        .lines
        .iter()
        .map(|line| ((&line.from, &line.to), line))
        .collect();
    for ((from, to), look) in pairs.keys().zip(&mut *looks) {
        if !is_row(from) && !is_row(to) {
            continue;
        }
        let line = lines.get(&(from, to));
        let calls = is_row(from) && is_service(to);
        if calls {
            said.insert(to);
        }
        *look = LineLook {
            word: line.and_then(|line| line.word.clone()),
            quiet: line.is_none() && !calls,
        };
    }
    for ((from, to), look) in pairs.keys().zip(looks) {
        if *from == frame.part && said.contains(to) {
            *look = LineLook {
                word: None,
                quiet: true,
            };
        }
    }
}

/// The files of a folder, at any depth, that are no folder.
fn files_in(index: &Index, at: usize) -> Vec<usize> {
    let mut found = Vec::new();
    let mut next = index.children[at].clone();
    while let Some(at) = next.pop() {
        if index.is_folder(at) || is_folder(index.part(at)) {
            next.extend(&index.children[at]);
        } else {
            found.push(at);
        }
    }
    found.sort_unstable();
    found
}
