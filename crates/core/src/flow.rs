//! The picture of a request in an App whose folders have no fixed names
//! (33c, 33d): the folders of `src/` by what a request reaches in them, with
//! one shared line for each relation that several of them have.

mod apps;
mod around;
mod asks;
mod boxes;
mod browser;
mod ends;
mod facts;
mod layout;
mod level;
mod lines;
mod module;
mod more;
mod outside;
mod pages;
mod pairs;
mod places;
mod roads;
mod source;
#[cfg(test)]
mod tests;
mod texts;
mod ways;

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::StableName;

use crate::request::{LineLook, More, Row};
use crate::tree::TopFolder;

pub(crate) use apps::flows;
pub(crate) use level::with_flows;
pub(crate) use outside::{is_sql, mail_notes, notes, service_word, table_words};
pub(crate) use places::places;
pub use places::{FlowPlaces, SharedPlace};
pub(crate) use texts::{NOT_READ, first_names, main_tables_of as main_tables, path_of, url_starts};

/// The column of a box of `src/`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Column {
    /// The file or the folder that joins the routers.
    WayIn,
    /// It holds the code of a URL.
    Answers,
    /// No URL: a request reaches a table, a page or a service in it.
    Asked,
    /// No request reaches one of them in it.
    Helper,
}

/// One folder or file directly in `src/`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowBox {
    pub part: StableName,
    pub name: String,
    pub column: Column,
    /// The number of the URLs that it answers.
    pub urls: usize,
    pub kind: String,
    /// For whom it is asked: `for orders/`. Never cut (D834).
    pub aside: Option<String>,
    /// The lines of a large box; the last one goes first when the column is
    /// too high.
    pub lines: Vec<String>,
    /// The words of the box as a small one.
    pub small: String,
    /// True when it calls an outside service: it is last in its column.
    pub calls: bool,
    pub removed: bool,
}

impl FlowBox {
    /// The number of the parts that use a helper: the most used is first.
    fn users(&self) -> usize {
        self.small.parse().unwrap_or(0)
    }
}

/// The folder of the pages, with its rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pages {
    pub path: String,
    pub name: String,
    pub rows: Vec<Row>,
}

/// The folder of the files for the browser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Browser {
    /// Its path from the root.
    pub path: String,
    pub part: StableName,
    pub name: String,
    pub kind: String,
    pub lines: Vec<String>,
    /// The word of the line from the pages.
    pub loads: Option<String>,
}

/// What the picture of an App needs from the facts of its reader: it is
/// beside the map data, never in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flow {
    pub app: StableName,
    /// The path of `src/` from the root, and the number of its files.
    pub source: String,
    /// The name of its frame: `src/`, or `Go packages` for a module whose
    /// code is in several folders.
    pub name: String,
    pub files: usize,
    /// The folders at the top of a module that the picture shows.
    pub(crate) held: BTreeSet<String>,
    /// The part of the folder of a module, whose files are in several boxes.
    pub(crate) split: Option<StableName>,
    pub boxes: Vec<FlowBox>,
    /// The boxes of the parts below each box, and of the files of the App.
    pub(crate) homes: BTreeMap<StableName, StableName>,
    /// The real pairs that a request passes: who runs or asks whom.
    pub asks: BTreeSet<(StableName, StableName)>,
    pub pages: Option<Pages>,
    pub browsers: Vec<Browser>,
    /// `reads and writes`, by what the SQL of the requests does.
    pub store_word: Option<String>,
    /// The number of the tables that a request can reach.
    pub tables: usize,
    /// The number of all its tables.
    pub all_tables: usize,
    /// The lines that only name a type of a library: they ask nothing.
    pub(crate) types: BTreeSet<(String, Option<u32>)>,
    /// The words of a folder at the top that a request reaches.
    pub tops: BTreeMap<String, String>,
    /// The counts of the line at the bottom.
    pub summary: String,
}

/// The picture of one App with its lines, on its level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowPicture {
    pub source: String,
    pub name: String,
    pub files: usize,
    pub(crate) held: BTreeSet<String>,
    pub boxes: Vec<FlowBox>,
    pub pages: Option<Pages>,
    /// How many rows of the pages the picture does not draw.
    pub more: More,
    /// The helpers that the picture does not draw, and the row for them.
    pub hidden: BTreeSet<StableName>,
    pub more_helpers: More,
    pub browsers: Vec<Browser>,
    /// The words on a box outside the App: `49 tables`.
    pub notes: BTreeMap<StableName, String>,
    /// The look of each line of the level, at the same position.
    pub lines: Vec<LineLook>,
    pub tops: BTreeMap<String, String>,
    pub summary: String,
    /// The lines of the compared map between the boxes of this picture.
    pub before: BTreeSet<(StableName, StableName)>,
}

/// The name of a folder of the tree with no part.
pub(crate) fn folder_box(path: &str) -> StableName {
    StableName::from_text(&format!("{}{path}", crate::levels::FOLDER_PREFIX))
}

impl FlowPicture {
    /// True when the frame is not one folder: the code of a module (33e).
    pub(crate) fn is_module(&self) -> bool {
        !self.name.ends_with('/')
    }

    /// The quiet boxes: not the folders that are open, and with the words of
    /// the ones that a request reaches (33c). `home` is the folder of the App.
    pub(crate) fn name_tops(&self, home: &str, quiet: &mut Vec<TopFolder>) {
        let pages = self.pages.as_ref().map(|pages| pages.path.as_str());
        // The frame of a module is no folder at the top.
        let source = (!self.is_module()).then_some(self.source.as_str());
        let browsers = self.browsers.iter().map(|own| own.path.as_str());
        let open: Vec<&str> = source.into_iter().chain(pages).chain(browsers).collect();
        quiet.retain(|folder| {
            let top = source::inside(home, &folder.path).and_then(|own| own.split('/').next());
            if top.is_some_and(|top| self.held.contains(top)) {
                return false;
            }
            let is_open =
                |path: &str| folder.path == path || folder.path.starts_with(&format!("{path}/"));
            !open.iter().copied().any(is_open)
        });
        for folder in quiet {
            let own = if home == "." {
                Some(folder.path.as_str())
            } else {
                folder.path.strip_prefix(home)
            };
            let first = own.and_then(|own| own.trim_start_matches('/').split('/').next());
            if let Some(words) = first.and_then(|first| self.tops.get(first)) {
                folder.text.clone_from(words);
                folder.is_counted = true;
            }
        }
    }
}
