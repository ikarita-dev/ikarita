//! The other crates of a workspace beside an open folder (33i, "Rust"): each one is a row, and many of them are rows of the folder that holds them.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::Role;

use super::files::{Files, Use};
use super::outside::files_use_it;
use super::row;
use crate::request::changed::More;
use crate::request::numbers::count;
use crate::request::{Item, Look};

/// The most crates with a row of their own at the right.
pub(super) const MOST: usize = 8;
/// The most rows of the folder with the crates.
const ROWS: usize = 6;

impl Files<'_> {
    /// The other crate that holds a part.
    pub(super) fn other_crate(&self, at: usize) -> Option<usize> {
        let chain = &self.index.chains[at];
        let is_app = |at: usize| !self.index.is_folder(at) && self.part(at).role == Role::App;
        let app = chain.iter().copied().find(|&at| is_app(at))?;
        (app != self.app && self.joins && self.part(app).name.is_crate()).then_some(app)
    }

    /// True when the code only names a type of a crate, and no request goes
    /// from the file into the code of the crate.
    pub(super) fn only_names_crate(&self, own: &Use) -> Option<bool> {
        let to = own.to;
        if self.index.is_folder(to) || !self.part(to).name.is_crate() || !self.joins {
            return None;
        }
        let steps = self.work.steps.get(&self.part(own.from).code.path);
        let is_in = |path: &String| {
            let at = self.at(path);
            at.is_some_and(|at| self.index.chains[at].contains(&to))
        };
        Some(steps.is_some_and(|steps| !steps.iter().any(is_in)))
    }

    /// The row of another crate, beside the folder.
    pub(super) fn crate_row(&self, at: usize, callers: Option<usize>) -> Item {
        let text = match callers {
            Some(files) => Some(files_use_it(files)),
            None => self.holds(at),
        };
        let name = self.crate_name(at);
        let word = &self.part(at).word;
        let text = text.map_or_else(|| word.clone(), |text| format!("{word} · {text}"));
        self.small(at, name, Some(text))
    }

    /// The name of its folder, as in the list; the one of the crate when it
    /// is the top folder.
    fn crate_name(&self, at: usize) -> String {
        let part = self.part(at);
        let folder = part.code.path.split_once("/src/").map(|own| own.0);
        folder.map_or_else(
            || part.label.clone(),
            |path| format!("{}/", path.rsplit('/').next().unwrap_or(path)),
        )
    }

    /// The folder that holds a crate.
    pub(super) fn crate_holder(&self, at: usize) -> Option<usize> {
        let mut chain = self.index.chains[at].iter().rev().copied();
        chain.find(|&own| self.index.is_folder(own))
    }

    /// The folder with the crates that the open one uses: the ones that the
    /// most rows use.
    pub(super) fn crates_frame(&self, at: usize, used: &BTreeMap<usize, BTreeSet<usize>>) -> Item {
        let mut crates: Vec<usize> = used.keys().copied().collect();
        crates.sort_by_key(|own| (std::cmp::Reverse(used[own].len()), *own));
        let (shown, more) = self.choose(&crates, ROWS);
        let name = format!("{}/", self.index.name(at).key());
        let word = crates.first().map_or("", |&own| &self.part(own).word);
        let number = count(used.len(), word, &format!("{word}s"));
        let text = format!("{number} used here");
        let mut item = row(self.index.name(at), name, Some(text));
        item.look = Look::Frame;
        item.items = shown.iter().map(|&at| self.crate_row(at, None)).collect();
        item.more = More { ..more };
        item
    }
}
