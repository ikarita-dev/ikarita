//! The picture of a request (33a, 33b): the stations of an App, the frames
//! and the boxes of its picture, the numbers on its boxes, the words on its
//! lines, and the places of all of them. An App with no way in keeps the
//! picture of 08a.

mod alone;
mod arrivals;
mod changed;
mod data;
mod deeper;
mod drawing;
mod folders;
mod head;
mod inside;
mod items;
mod join;
mod layout;
mod level;
mod libraries;
mod lines;
mod numbers;
mod outside;
mod places;
mod repository;
mod router;
mod shapes;
#[cfg(test)]
mod tests;
mod urls;
mod words;
mod work;

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{StableName, Station};

use crate::levels;

pub(crate) use changed::Changed;
pub use changed::More;
pub(crate) use changed::choose_rows;
pub(crate) use data::{Tables, tables, with_data};
pub(crate) use deeper::{app_of, apps_that_answer};
pub use inside::Inside;
pub(crate) use inside::package_levels;
pub(crate) use items::is_folder;
pub(crate) use join::{nest, shown};
pub(crate) use level::with_request;
pub(crate) use lines::JOBS;
pub(crate) use numbers::files as kinds_of_files;
pub(crate) use places::{decimal, path_of as drawn, places};
pub use repository::Repository;
pub(crate) use repository::{is_group, kind_group, with_repository};
pub(crate) use shapes::{Rect, on_grid, text_width};
pub(crate) use urls::{Declared, add_urls, paths_by_app, urls_of_files};
pub use work::Work;
pub(crate) use work::{names_type, type_lines, work};

/// What the picture of an App with a request has, besides the boxes and
/// the lines of its level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Request {
    /// The items directly in the frame of the App, in the order of the tree.
    pub items: Vec<Item>,
    /// How many of them the picture does not draw.
    pub more: More,
    /// The look of each line of the level, at the same position.
    pub lines: Vec<LineLook>,
    /// The lines of the compared map between the boxes of this picture.
    pub before: BTreeSet<(StableName, StableName)>,
    /// The words on a box outside the App: `7 tables` (33f).
    pub notes: BTreeMap<StableName, String>,
    /// The complete list of the tables of a database, for its card (33i).
    pub lists: BTreeMap<StableName, String>,
    /// The sides of the picture of an open folder (33i).
    pub inside: Option<Inside>,
    /// The first picture of a repository with several Apps (33j).
    pub repository: Option<Repository>,
}

/// The size of an item (33a, "The three sizes of an item"); a frame is an
/// open folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Frame,
    Large,
    Small,
}

impl Look {
    /// The machine value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Look::Frame => "frame",
            Look::Large => "large",
            Look::Small => "small",
        }
    }
}

/// One part of the picture of an App, inside the frame of its folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub part: StableName,
    pub look: Look,
    /// Its stations; for a frame, also the ones of the parts in it.
    pub stations: BTreeSet<Station>,
    /// The name as the tree shows it: with a final `/` for a folder.
    pub name: String,
    /// The line of facts of a large box, or the few words of a small one.
    pub text: Option<String>,
    /// The first sentence of its description, below the name (33i).
    pub about: Option<String>,
    pub items: Vec<Item>,
    /// The files and folders of a frame with no box of their own.
    pub rows: Vec<Row>,
    /// How many items of a frame the picture does not draw.
    pub more: More,
    pub removed: bool,
    /// True when it holds code that calls an outside service: its box stays
    /// before the box of another folder (D776).
    pub calls: bool,
    /// True when an answer to a request shows a page in it (33f).
    pub answers: bool,
    /// True when files in it declare URLs, as the plugins of an App do: a
    /// request comes to it too (33a, D1074).
    pub declares: bool,
    /// True for a folder that is its own routes: its frame shows its tree.
    pub whole: bool,
    /// The words of a row of such a frame.
    pub leaf: Option<folders::Leaf>,
    /// For the open folder of the helpers: the lines between its rows.
    pub opened: Option<work::Opened>,
}

/// One file or folder of a frame that needs no box of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    pub note: Option<String>,
}

/// How the picture draws one line of its level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LineLook {
    pub word: Option<String>,
    /// True for a line that shows only when a person selects one of its
    /// ends.
    pub quiet: bool,
}

impl Request {
    /// The lines that only the cards have (33j), by their place in the list:
    /// from one library to another, and the hidden ones of a folder.
    pub(crate) fn on_cards<'a>(
        &self,
        lines: impl Iterator<Item = (&'a StableName, &'a StableName)>,
    ) -> BTreeSet<usize> {
        if self.repository.is_none() {
            return BTreeSet::new();
        }
        let items = all_items(&self.items).into_iter();
        let libraries = items.filter(|item| repository::is_library(item));
        let libraries: BTreeSet<&StableName> = libraries.map(|item| &item.part).collect();
        let lines = lines.zip(&self.lines).enumerate();
        let on_cards = lines.filter(|(_, ((from, to), look))| {
            let has_folder = levels::is_folder(from) || levels::is_folder(to);
            look.quiet && has_folder || libraries.contains(from) && libraries.contains(to)
        });
        on_cards.map(|(at, _)| at).collect()
    }

    /// The folders of the picture of an open folder that can stand for files
    /// with their own lines (33i), and the folders of the first picture with
    /// their Apps (33j). None in the picture of an App.
    #[cfg(any(test, feature = "reference"))]
    pub(crate) fn folders(&self) -> Vec<(&StableName, &[StableName])> {
        if let Some(own) = &self.repository {
            let folders = own.folders.iter();
            return folders.map(|(name, all)| (name, all.as_slice())).collect();
        }
        let Some(own) = &self.inside else {
            return Vec::new();
        };
        let around = [&own.left, &own.right].into_iter();
        let around = around.flat_map(|items| all_items(items));
        let around = around.filter(|item| item.name.ends_with('/'));
        let frames = all_items(&self.items).into_iter();
        let frames = frames.filter(|item| item.look == Look::Frame);
        let all = around.chain(frames);
        all.map(|item| (&item.part, [].as_slice())).collect()
    }
}

impl Item {
    /// The item and each item in it.
    pub(crate) fn all(&self) -> Vec<&Item> {
        let mut list = vec![self];
        let mut next = 0;
        while let Some(item) = list.get(next).copied() {
            list.extend(&item.items);
            next += 1;
        }
        list
    }

    /// True for a station itself, not only for a frame that holds one.
    pub(crate) fn is_big(&self) -> bool {
        self.look != Look::Small
    }
}

/// Each item of a list, at any depth.
pub(crate) fn all_items(items: &[Item]) -> Vec<&Item> {
    items.iter().flat_map(Item::all).collect()
}
