//! Which files of a large folder have a row, and in which order (33i): the
//! rows of the first picture, then the files that ask the most.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use ikarita_model::Role;

use super::files::Files;
use crate::request::folders::urls;
use crate::request::work::rows_of;

/// The rows that the first picture has for a folder of helpers, by their
/// file: the place and the words of each one.
pub(super) type Helpers = BTreeMap<usize, (usize, String)>;

/// The place of a part in a full folder: the lowest one is first.
type Rank = (usize, usize, Reverse<usize>, Reverse<usize>);

impl Files<'_> {
    pub(super) fn find_helpers(&self) -> Helpers {
        // The rows of a folder of routes are its URLs.
        if self.url_count() > 0 {
            return Helpers::new();
        }
        let rows = rows_of(
            self.index,
            self.open,
            self.work,
            self.uses().into_iter().map(|own| own.relation),
        );
        let rows = rows.into_iter().enumerate();
        rows.filter_map(|(place, item)| {
            let at = self.index.find(&item.part)?;
            Some((at, (place, item.text?)))
        })
        .collect()
    }

    fn users(&self, at: usize) -> usize {
        let near = self.levels.near[at].iter();
        let ends = near.filter_map(|&number| self.levels.ends[number]);
        ends.filter(|(_, to)| *to == at).count()
    }

    /// How many files use a part, or a folder with the files in it.
    pub(super) fn used(&self, at: usize) -> usize {
        match self.is_folder(at) {
            true => {
                let files = self.files_below(at);
                self.users(at) + files.iter().map(|&at| self.users(at)).sum::<usize>()
            }
            false => self.users(at),
        }
    }

    pub(super) fn rank(&self, at: usize) -> Rank {
        let files = self.files_below(at);
        let helper = files.iter().filter_map(|at| self.helpers.get(at));
        if let Some(place) = helper.map(|(place, _)| *place).min() {
            return (0, place, Reverse(0), Reverse(0));
        }
        // A folder: how many of its files ask the data or a service.
        let asks = |at: usize| {
            let services = self.from(at);
            let services = services.filter(|own| self.part(own.to).role == Role::Outside);
            self.tables(at).map_or(0, BTreeMap::len) + services.count()
        };
        let asks = Reverse(match self.is_folder(at) {
            true => files.iter().filter(|&&at| asks(at) > 0).count(),
            false => asks(at),
        });
        let users = Reverse(self.used(at));
        let kind = if files.iter().any(|&at| !urls(self.part(at)).is_empty()) {
            return (1, usize::from(self.is_folder(at)), Reverse(0), Reverse(0));
        } else if !self.is_folder(at) && self.has_unread(at) {
            return (1, 0, Reverse(0), Reverse(0));
        } else if self.is_crate && self.asking(at) > 0 {
            // A folder of handlers is no less than one file of them.
            let asking = Reverse(self.asking(at));
            return (2, 0, asking, Reverse(self.used(at)));
        } else if self.is_folder(at) {
            3
        } else if self.does(at).is_some() {
            2
        } else {
            4
        };
        (kind, 0, asks, users)
    }

    /// The parts directly in a full folder, the ones that say the most first.
    pub(super) fn by_rank(&self, at: usize) -> Vec<usize> {
        let mut all = self.index.children[at].clone();
        // The files of a Go package are the package, and the folders are other
        // packages.
        let last = |at: usize| self.is_go() && self.is_folder(at);
        all.sort_by_cached_key(|&at| (last(at), self.rank(at), self.index.name(at).clone(), at));
        all
    }

    /// `14 files use it`: for a row of a full folder with nothing else to say.
    pub(super) fn used_by(&self, at: usize) -> Option<String> {
        // An import names the Go package, and not which file of it: the number
        // would be too small.
        let package = self.index.chains[at].iter().rev().nth(1);
        if self.is_go() && package.is_some_and(|&own| self.users(own) > 0) {
            return None;
        }
        match self.users(at) {
            0 => None,
            1 => Some("1 file uses it".to_owned()),
            many => Some(format!("{many} files use it")),
        }
    }
}
