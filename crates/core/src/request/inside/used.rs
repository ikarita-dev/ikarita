//! What a folder outside gives the open one (33i): which of its
//! files come first, and how many of them the open one uses.

use std::collections::BTreeSet;

use ikarita_model::Role;

use super::files::{Files, Use};
use crate::request::numbers::count;

impl Files<'_> {
    /// What a closed folder outside has, where the numbers beside it say what
    /// the open folder uses: `has 42 files`.
    pub(super) fn holds_in_all(&self, at: usize) -> Option<String> {
        let own = self.holds(at)?;
        let is_number = own.starts_with(|first: char| first.is_ascii_digit());
        let is_total = is_number && (self.is_go() || self.joins && own.contains(" file"));
        Some(if is_total { format!("has {own}") } else { own })
    }

    /// The databases that the files at or below a part ask.
    fn databases(&self, at: usize) -> BTreeSet<usize> {
        let ask = |at: usize| {
            let own = self.stores_of(at).map(|own| own.to);
            own.collect::<Vec<_>>()
        };
        let files = self.files_below(at).into_iter();
        let own: BTreeSet<usize> = files.flat_map(ask).collect();
        if !own.is_empty() || self.is_folder(at) {
            return own;
        }
        self.beside(at).flat_map(ask).collect()
    }

    fn stores_of(&self, at: usize) -> impl Iterator<Item = Use<'_>> {
        self.from(at).filter(|own| {
            let part = self.part(own.to);
            part.role == Role::Data && !part.is_folder_part()
        })
    }

    /// The database of a Go file that names none, when another file of its
    /// package imports the driver of the only one.
    pub(super) fn package_store(&self, at: usize) -> Option<Use<'_>> {
        if !self.is_go() || self.is_folder(at) || self.stores_of(at).next().is_some() {
            return None;
        }
        let all: Vec<Use> = self
            .beside(at)
            .flat_map(|at| self.stores_of(at).collect::<Vec<_>>())
            .collect();
        let stores: BTreeSet<usize> = all.iter().map(|own| own.to).collect();
        all.into_iter().next().filter(|_| stores.len() == 1)
    }

    /// The code files of the package of a Go file: one of them opens the
    /// database for all of them.
    pub(super) fn beside(&self, at: usize) -> impl Iterator<Item = usize> {
        let package = self.index.chains[at].iter().rev().nth(1);
        let files = package.map_or(&[][..], |&own| &self.index.children[own]);
        files.iter().copied().filter(|&at| self.has_code(at))
    }

    /// True for a package that only helps the tests.
    pub(super) fn is_helper(&self, at: usize) -> bool {
        let part = (!self.index.is_folder(at)).then(|| self.part(at));
        part.is_some_and(|part| self.work.test_helpers.contains(&part.name))
    }

    /// True for the code of such a package, when it is not the open part: what
    /// a test uses is no use of the app. Its own picture has it.
    pub(super) fn is_for_tests(&self, at: usize) -> bool {
        if self.work.test_helpers.is_empty() {
            return false;
        }
        let mut near = self.index.chains[at].iter().rev().take(2);
        near.any(|&at| self.is_helper(at) && !self.index.chains[self.open].contains(&at))
    }

    /// The files that ask a database first, one for each database before a
    /// second one for the same; a package that the code only imports says less
    /// than a file.
    pub(super) fn askers_first(&self, files: &mut [(usize, usize)]) {
        // The folder of the drivers has all their databases: its files say more.
        files.sort_by_key(|&(_, at)| self.is_folder(at));
        let mut seen: BTreeSet<usize> = BTreeSet::new();
        let mut order: Vec<(usize, (usize, usize))> = Vec::new();
        for &own in &*files {
            let asked = self.databases(own.1);
            let place = match (asked.is_subset(&seen), asked.is_empty()) {
                (false, _) => 0,
                _ if self.is_folder(own.1) => 3,
                (true, false) => 1,
                (true, true) if self.asks(own.1) => 1,
                _ => 2,
            };
            seen.extend(asked);
            order.push((place, own));
        }
        order.sort_by_key(|(place, _)| *place);
        for (to, (_, own)) in files.iter_mut().zip(order) {
            *to = own;
        }
    }

    /// `83 packages used here`: the number of what the lines reach, and not of
    /// all the files of the folder.
    pub(super) fn packages_used<'f>(
        &self,
        files: impl Iterator<Item = &'f usize>,
        is_left: bool,
    ) -> String {
        let files: Vec<usize> = files.copied().collect();
        let many = files.len();
        let packages = files.iter().filter(|at| self.is_folder(**at)).count();
        match (is_left, packages == many) {
            (true, true) if many == 1 => "1 package uses it".to_owned(),
            (true, true) => format!("{many} packages use it"),
            (true, false) => format!("{many} use it"),
            (false, true) => format!("{} used here", count(many, "package", "packages")),
            (false, false) => format!("{many} used here"),
        }
    }
}
