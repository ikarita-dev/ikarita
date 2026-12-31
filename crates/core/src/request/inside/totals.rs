//! The numbers in the head of an open folder (33i): its URLs and its tables.

use std::collections::{BTreeMap, BTreeSet};

use super::Inside;
use super::files::Files;
use crate::levels::{Band, PictureBox};
use crate::request::folders::urls;
use crate::request::numbers::count;
use crate::request::outside::Notes;

impl Files<'_> {
    pub(super) fn url_count(&self) -> usize {
        if self.is_go() {
            // The first picture counts the files of the package only.
            let files = self.own_files().into_iter();
            let urls = files.flat_map(|at| urls(self.part(at)));
            let paths = urls.filter_map(|own| Some(own.split(' ').next_back()?.to_owned()));
            return paths.collect::<BTreeSet<String>>().len();
        }
        self.count_urls(self.open)
    }

    /// The URLs below a part. Two files of a crate can answer one address
    /// with two methods: it counts one time, as in the first picture.
    pub(super) fn count_urls(&self, at: usize) -> usize {
        if !self.is_crate {
            let files = self.files_below(at);
            return files.iter().map(|&at| urls(self.part(at)).len()).sum();
        }
        let mut found: BTreeSet<String> = BTreeSet::new();
        // Also the ones of `mod admin { … }` in a file.
        let mut next = vec![at];
        while let Some(at) = next.pop() {
            if !self.index.is_folder(at) {
                let own = urls(self.part(at)).into_iter();
                found.extend(own.filter_map(|own| Some(own.split(' ').next_back()?.to_owned())));
            }
            next.extend(&self.index.children[at]);
        }
        found.len()
    }

    /// The files that the head counts: a Go package has only the ones that are
    /// directly in its folder.
    fn own_files(&self) -> Vec<usize> {
        let mut files = self.files_below(self.open);
        files.retain(|&at| !self.is_go() || self.index.children[self.open].contains(&at));
        files
    }

    /// How many tables the files of the open folder of a crate ask: the
    /// boxes beside it can ask other ones.
    pub(super) fn table_count(&self) -> usize {
        if !self.is_crate {
            return 0;
        }
        let files = self.own_files();
        let tables = files.iter().filter_map(|&at| self.tables(at));
        let names: BTreeSet<&String> = tables.flat_map(BTreeMap::keys).collect();
        names.len()
    }

    /// How many tables the head says: none when the box of the database is in
    /// the picture. It counts also the tables that the folder asks through
    /// other files, and two numbers of tables have no meaning for a reader.
    pub(super) fn head_tables(&self, boxes: &[PictureBox], notes: &Notes) -> usize {
        let stores = boxes.iter().filter(|item| item.band == Band::Store);
        let mut noted = stores.filter(|item| notes.contains_key(&item.part));
        match noted.next() {
            Some(_) => 0,
            None => self.table_count(),
        }
    }

    /// True when the crate has routes that its reader does not read: some of
    /// them can be in this folder.
    pub(super) fn can_miss_urls(&self) -> bool {
        self.is_crate && self.work.gaps.contains(&self.part(self.app).name)
    }
}

impl Inside {
    /// `3 URLs, some can be missing · 5 tables · `, before the number of the
    /// parts in the folder.
    pub(crate) fn numbers(&self) -> String {
        let mut words = Vec::new();
        if self.urls > 0 {
            let missing = if self.can_miss_urls {
                ", some can be missing"
            } else {
                ""
            };
            words.push(format!("{}{missing} · ", count(self.urls, "URL", "URLs")));
        }
        if self.tables > 0 {
            words.push(format!("{} · ", count(self.tables, "table", "tables")));
        }
        words.concat()
    }
}
