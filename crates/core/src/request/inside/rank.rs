//! Which files of a large folder have a row, and in which order (33i): the
//! rows of the first picture, then the files that ask the most.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{FactName, Interface, Role};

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
        // `urls.py` has the addresses that `views.py` answers.
        let has_urls = |at: usize| {
            !urls(self.part(at)).is_empty() || self.is_python() && self.joined_urls(at).is_some()
        };
        let kind = if files.iter().any(|&at| has_urls(at)) {
            // Where the request comes in, then the files that join the routes.
            let place = match self.is_folder(at) {
                true => 3,
                false if self.is_way_in(at) => 0,
                false if self.is_python() && self.joined_urls(at).is_some() => 1,
                false => 2,
            };
            return (1, place, Reverse(0), Reverse(0));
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

    /// True for an App whose rows say which files they use when they do nothing
    /// else that the map knows.
    pub(super) fn fills_rows(&self) -> bool {
        self.is_go() || self.is_python() || self.joins && !self.is_crate
    }

    /// `shop:send-bills`: what a person types to run a file of commands.
    pub(super) fn commands(&self, at: usize) -> Option<String> {
        let own = self.part(at).entry_points.iter();
        let own = own.filter(|own| own.interface == Interface::Cli && self.has_models());
        let own: BTreeSet<&str> = own.map(|own| own.label.as_str()).collect();
        let mut fixed = own.iter().filter(|name| !name.contains('…'));
        match own.len() {
            0 | 1 => fixed.next().map(|name| (*name).to_owned()),
            many => Some(format!("{many} commands")),
        }
        .filter(|_| self.fills_rows())
    }

    /// `shows edit.blade.php`: for a file with a page and nothing else to say.
    pub(super) fn shows(&self, at: usize) -> Option<String> {
        let pages =
            (self.fills_rows() && !self.is_folder(at)).then(|| self.part(at).pages.as_slice())?;
        match pages {
            [] => None,
            [only] => {
                let name = only.label.rsplit('/').next().unwrap_or(&only.label);
                Some(format!("shows {name}"))
            }
            more => Some(format!("shows {} pages", more.len())),
        }
    }

    /// `24 files extend it`: for a base class that almost each file of its
    /// kind extends, which has no lines. None when two files have its name.
    pub(super) fn extended_by(&self, at: usize) -> Option<String> {
        let name = |at: usize| self.file(at)?.rsplit('/').next()?.split('.').next();
        let own = name(at).filter(|_| self.has_models())?;
        let files = self.files_below(self.app);
        let extends = |at: &&usize| {
            let mut facts = self.part(**at).facts.iter();
            facts.any(|fact| fact.name == FactName::BaseClass && fact.value == own)
        };
        let number = files.iter().filter(extends).count();
        let is_only = files.iter().filter(|&&at| name(at) == Some(own)).count() == 1;
        (is_only && number > 0).then(|| match number {
            1 => "1 file extends it".to_owned(),
            many => format!("{many} files extend it"),
        })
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
