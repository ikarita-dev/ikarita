//! Where a request comes in for an open folder of an App whose folders have no fixed names (33i, "Rust"), and the parts of such an App: a module can be a file and a folder.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{FactKind, Part, StableName};

use super::files::{Files, Use};
use super::layout::fitting;
use super::lines::{Drawn, Lines, add};
use super::row;
use super::words::REQUESTS;
use crate::request::folders::urls;
use crate::request::numbers::count;
use crate::request::{Item, LineLook, Work};

/// The longest address with room beside the name of its file.
const ADDRESS: usize = 22;

type Ways = BTreeMap<String, BTreeMap<String, BTreeSet<String>>>;

/// True for a part whose place is its own file, also when it has parts in it.
pub(super) fn is_module(part: &Part) -> bool {
    part.name.is_module()
}

impl Files<'_> {
    /// True for a file, and for a module with other ones in it: both have
    /// code of their own.
    pub(super) fn has_code(&self, at: usize) -> bool {
        !self.index.is_folder(at)
            && !self.is_inline(at)
            && (is_module(self.part(at)) || !self.is_folder(at))
    }

    /// The name of the own file of a part that has other ones in it, for its
    /// row: `mod.rs`, or `lib.rs` of a crate.
    pub(super) fn own_file(&self, at: usize) -> Option<StableName> {
        if self.index.is_folder(at) || self.index.children[at].is_empty() {
            return None;
        }
        let part = self.part(at);
        let is_crate = part.name.is_crate();
        if !is_crate && !self.is_folder(at) && at != self.open {
            return None;
        }
        let is_file = is_module(part) || is_crate;
        is_file.then(|| StableName::from_text(&format!("file:{}", part.code.path)))
    }

    /// The part of a box.
    pub(super) fn node(&self, name: &StableName) -> Option<usize> {
        let path = name.as_str().strip_prefix("file:");
        self.index.find(name).or_else(|| self.at(path?))
    }

    /// The files of a row: the own file of a part alone, or all in a folder.
    pub(super) fn files_of(&self, at: usize, item: &Item) -> Vec<usize> {
        match self.own_file(at).as_ref() == Some(&item.part) {
            true => vec![at],
            false => self.files_below(at),
        }
    }

    /// The row of the own file of a part, when its code does something.
    pub(super) fn file_row(&self, at: usize) -> Option<Item> {
        let path = self.file(at)?;
        let text = self.does_itself(at);
        if text.is_none() && !self.work.steps.contains_key(path) {
            return None;
        }
        let name = path.rsplit('/').next().unwrap_or(path);
        self.file_item(at, name, text)
    }

    pub(super) fn file_item(&self, at: usize, name: &str, text: Option<String>) -> Option<Item> {
        let part = self.own_file(at)?;
        Some(row(&part, name.to_owned(), fitting(name, text, true)))
    }

    /// The path of the own file of a part, from the folder with the code.
    pub(super) fn file_path(&self, at: usize) -> &str {
        let app = &self.part(self.app).code.path;
        let source = app.rfind('/').map_or("", |end| &app[..=end]);
        let own = &self.part(at).code.path;
        own.strip_prefix(source).unwrap_or(own)
    }

    /// True for `mod read { … }`: its code is in the file of another module.
    pub(super) fn is_inline(&self, at: usize) -> bool {
        !self.index.is_folder(at) && is_module(self.part(at)) && self.part(at).span.is_some()
    }

    /// The module whose file has the code of a part.
    pub(super) fn file_of(&self, at: usize) -> usize {
        let mut chain = self.index.chains[at].iter().rev().copied();
        let file = chain.find(|&own| !self.is_inline(own));
        file.filter(|_| self.is_inline(at)).unwrap_or(at)
    }

    pub(super) fn file(&self, at: usize) -> Option<&str> {
        self.has_code(at).then(|| self.part(at).code.path.as_str())
    }

    /// The files that join routes, with the ones that answer them.
    fn ways(&self) -> &Ways {
        static NONE: Ways = Ways::new();
        if self.has_places() {
            &self.work.requests.by_place
        } else if self.is_crate {
            &self.work.requests.ways
        } else {
            &NONE
        }
    }

    /// How many addresses a file joins that other files answer.
    pub(super) fn joined_urls(&self, at: usize) -> Option<String> {
        let path = self.file(at)?;
        // The way in says each address that comes in there, also its own ones.
        let whole = self.work.requests.ways.get(path);
        let whole = whole.filter(|_| self.is_python());
        let answers = whole.or_else(|| self.ways().get(path))?;
        answers.keys().any(|answer| answer != path).then(|| {
            let urls: BTreeSet<&String> = answers.values().flatten().collect();
            // The words of the first picture.
            let places = self.work.requests.places.get(path);
            // A Go file with routes of its own only: the files that answer.
            let places = places.filter(|own| !self.has_places() || own.len() > 1);
            let places = places.map_or(answers.len(), BTreeSet::len);
            let files = count(places, "file", "files");
            if let Some(only) = urls
                .first()
                .filter(|_| self.has_places() && urls.len() == 1)
            {
                return (*only).clone();
            }
            format!("{} in {files}", count(urls.len(), "URL", "URLs"))
        })
    }

    /// True for an App of Go: a part is a folder with all of its files.
    pub(super) fn is_go(&self) -> bool {
        self.part(self.app).name.is_go_module()
    }

    /// True for an App of Python: a part is a file, in packages of any name.
    pub(super) fn is_python(&self) -> bool {
        self.part(self.app).name.is_python_app()
    }

    /// True for an App where the file that has an address is often another one
    /// than the one that answers it: `urls.py` runs `views.py`.
    fn has_places(&self) -> bool {
        self.is_go() || self.is_python()
    }

    /// True for a file with routes that another file runs: the request comes
    /// in there first.
    pub(super) fn is_run(&self, at: usize) -> bool {
        let path = self.file(at).filter(|_| self.has_places());
        let mut ways = self.ways().iter();
        path.is_some_and(|path| ways.any(|(from, own)| from != path && own.contains_key(path)))
    }

    /// True for a file of Python where a request comes in, also when it answers
    /// each address itself.
    pub(super) fn is_way_in(&self, at: usize) -> bool {
        let path = self.file(at).filter(|_| self.is_python());
        path.is_some_and(|path| self.work.requests.ways.contains_key(path))
    }

    /// The files with an address: where a request comes in, then the ones that
    /// join the routes of other files, then the ones that answer.
    pub(super) fn with_routes(&self, all: &[usize]) -> Vec<usize> {
        let place = |at: usize| match self.is_python() {
            true if self.is_way_in(at) => Some(0),
            true if self.joined_urls(at).is_some() => Some(1),
            _ => (!urls(self.part(at)).is_empty()).then_some(2),
        };
        let files = all.iter().copied().filter(|&at| !self.is_folder(at));
        let mut found: Vec<(usize, usize)> =
            files.filter_map(|at| Some((place(at)?, at))).collect();
        found.sort_by_key(|own| own.0);
        found.into_iter().map(|own| own.1).collect()
    }

    /// True for a file whose addresses go to two or more other files.
    pub(super) fn joins_many(&self, at: usize) -> bool {
        let answers = self.file(at).and_then(|path| self.ways().get(path));
        answers.is_some_and(|own| own.len() > 1)
    }

    /// `answers 7 URLs`: the code of these addresses is in this file, and
    /// another file has them.
    pub(super) fn answers_urls(&self, at: usize) -> Option<String> {
        let path = self.file(at).filter(|_| self.has_places())?;
        if !urls(self.part(at)).is_empty() {
            return None;
        }
        let ways = self.ways().values();
        let found: BTreeSet<&String> = ways.filter_map(|own| own.get(path)).flatten().collect();
        let one = found
            .first()
            .filter(|own| found.len() == 1 && own.len() <= ADDRESS);
        if let Some(one) = one {
            return Some((*one).clone());
        }
        (!found.is_empty()).then(|| format!("answers {}", count(found.len(), "URL", "URLs")))
    }

    /// The URLs that a Go package answers for a file of another package.
    pub(super) fn answered_below(&self, at: usize) -> usize {
        if !self.is_go() {
            return 0;
        }
        let files = self.files_below(at);
        let paths = files.into_iter().filter_map(|at| self.file(at));
        let ways = || self.ways().values();
        let urls = paths.flat_map(|path| ways().filter_map(move |own| own.get(path)));
        urls.flatten().collect::<BTreeSet<&String>>().len()
    }

    /// True when the first file joins the route that the second one answers.
    fn answers(&self, from: usize, to: usize) -> bool {
        let ends = self.file(from).zip(self.file(to));
        ends.is_some_and(|(from, to)| {
            let ways = self.ways().get(from);
            from != to && ways.is_some_and(|own| own.contains_key(to))
        })
    }

    /// True for a relation with a line of the way in.
    pub(super) fn is_way(&self, own: &Use) -> bool {
        self.joins && self.answers(own.from, own.to)
    }

    /// True when the code that answers names the file that joins its routes:
    /// the request goes the other way.
    pub(super) fn goes_back(&self, own: &Use) -> bool {
        self.joins && self.answers(own.to, own.from)
    }

    /// True when the first file of a relation runs the code of the other one
    /// for a request.
    pub(super) fn runs(&self, own: &Use) -> bool {
        let mut found = own.relation.found.iter();
        found.any(|found| found.fact == FactKind::RunsRoute) || self.answers(own.from, own.to)
    }

    /// True for a file outside that this folder runs: it is after the folder,
    /// also when a view of its addresses is here.
    pub(super) fn is_run_here(&self, at: usize) -> bool {
        let mut own = self.own.iter();
        self.is_python() && !self.is_way_in(at) && own.any(|&own| self.answers(own, at))
    }

    /// The files outside that join the routes of this folder.
    pub(super) fn ways_in(&self) -> BTreeSet<usize> {
        let own: BTreeSet<&str> = self.own.iter().filter_map(|&at| self.file(at)).collect();
        let ways = self.ways().iter();
        let ways = ways.filter(|(_, answers)| answers.keys().any(|path| own.contains(&**path)));
        ways.filter_map(|(path, _)| self.at(path))
            .filter(|&at| !self.is_run_here(at))
            .filter(|at| !self.own.contains(at) && self.index.chains[*at].contains(&self.app))
            .collect()
    }

    /// The part of a file.
    pub(super) fn at(&self, path: &str) -> Option<usize> {
        let modules = self.levels.modules.get(path);
        modules.or_else(|| self.levels.files.get(path)).copied()
    }

    /// The lines `runs` from each file that joins routes to the ones that
    /// answer them, when an end is in the folder. The routes can pass other
    /// files between the two, so the map can have no relation for a pair.
    pub(super) fn add_ways(&self, drawn: &Drawn, found: &mut Lines) {
        for (path, answers) in self.ways() {
            let Some(from) = self.at(path) else {
                continue;
            };
            let mut ends = BTreeSet::new();
            for to in answers.keys().filter_map(|path| self.at(path)) {
                if from == to || !self.own.contains(&from) && !self.own.contains(&to) {
                    continue;
                }
                if let Some(pair) = self.drawn(from, drawn).zip(self.drawn(to, drawn)) {
                    let numbers = self.from(from).filter(|own| own.to == to);
                    let numbers: Vec<usize> = numbers.map(|own| own.number).collect();
                    ends.insert((pair.0.0, pair.1.0, numbers));
                }
            }
            let own = |name: &StableName| self.is_own(name);
            let rows: BTreeSet<_> = ends.iter().map(|(_, to, _)| to.clone()).collect();
            let is_one = !self.own.contains(&from) && rows.len() > REQUESTS && rows.iter().all(own);
            for (from, to, numbers) in ends {
                let open = self.index.name(self.open);
                let to = if is_one { open.clone() } else { to };
                if from == to || from == *open {
                    continue;
                }
                let look = LineLook {
                    word: Some("runs".to_owned()),
                    quiet: false,
                };
                let pair = (from, to);
                let line = found.pairs.entry(pair.clone()).or_default();
                line.look = look.clone();
                for number in numbers {
                    add(found, pair.clone(), number, look.clone());
                }
            }
        }
    }
}

impl Work {
    /// True for a crate that a request passes: only then its folders say how.
    pub(super) fn passes<'a>(&self, mut paths: impl Iterator<Item = &'a str>) -> bool {
        paths.any(|path| self.requests.passed.contains(path))
    }

    /// True for a crate with the first picture of a request.
    pub(super) fn answers<'a>(&self, mut paths: impl Iterator<Item = &'a str>) -> bool {
        paths.any(|path| {
            self.requests
                .ways
                .values()
                .any(|own| own.contains_key(path))
        })
    }
}
