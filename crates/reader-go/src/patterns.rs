//! The entry-point patterns of the Go reader (03c, 05c): each pattern is
//! one small unit with its own example (D79). The unit is one Go package:
//! its built files that parse and have the name of the package. The owner
//! of each entry point is the Go package.

pub(crate) mod chi;
pub(crate) mod cobra;
pub(crate) mod net_http;
mod node;
mod receiver;
mod source;

pub(crate) use node::{
    call_name, default_name, field_children, is_library, items, line, local_names, nodes,
    string_literal, text, unparen,
};
pub(crate) use source::{GoSource, KEEP};

use std::cell::Cell;

use ikarita_model::{Budget, EntryPoint, Gives, Listed, NotLookedFor, PatternFound, Place};

use crate::parse::Syntax;

/// One pattern of the Go reader (03c).
pub(crate) trait GoPattern: Sync {
    /// The identifier, for example `chi-route`.
    fn id(&self) -> &'static str;
    /// What it gives.
    fn gives(&self) -> Gives;
    /// True for an import path that turns it on; `None` for a pattern that
    /// runs on each Go package.
    fn library(&self) -> Option<fn(&str) -> bool>;
    /// A new search of the pattern in one Go package, with its budget.
    fn search(&self, budget: Budget) -> Box<dyn GoSearch>;
    /// The items and the entries of one Go package, with this pattern
    /// alone, for the tests. It stops when the budget is at its end.
    #[cfg(test)]
    fn find(&self, unit: &GoUnit, budget: &mut Budget) -> PatternFound {
        let mut search = self.search(std::mem::take(budget));
        for sweep in 0..search.sweeps() {
            unit.each(|at, file, syntax| search.file(sweep, at, &file.path, syntax));
            search.after(sweep);
        }
        let (found, left) = search.end(unit);
        *budget = left;
        found
    }
}

/// The search of one pattern in one Go package. It sees the files one at
/// a time, in the order of the unit, in one or two sweeps; between the
/// sweeps it resolves what it took from the files.
pub(crate) trait GoSearch {
    /// How many sweeps over the files it needs: 1 or 2.
    fn sweeps(&self) -> usize;
    /// One file of a sweep: its index in the unit, its path and its tree.
    fn file(&mut self, sweep: usize, at: usize, path: &str, syntax: &Syntax);
    /// After the last file of a sweep.
    fn after(&mut self, _sweep: usize) {}
    /// What it found, and what is left of its budget.
    fn end(self: Box<Self>, unit: &GoUnit) -> (PatternFound, Budget);
}

/// The patterns of the Go reader, in the order of 05c. A new pattern adds
/// one line here (03c).
pub(crate) const PATTERNS: [&dyn GoPattern; 3] = [
    &net_http::NetHttpRoute,
    &chi::ChiRoute,
    &cobra::CobraCommand,
];

/// The unit of a Go pattern: one Go package (03c).
pub(crate) struct GoUnit {
    /// The files, in byte order of path. Each gives its syntax tree one
    /// at a time (see `source`).
    pub files: Vec<GoSource>,
    /// How many times a file of the unit was parsed again.
    parses: Cell<usize>,
}

impl GoUnit {
    pub(crate) fn new(files: Vec<GoSource>) -> Self {
        GoUnit {
            files,
            parses: Cell::new(0),
        }
    }

    /// One sweep of the patterns: each file with its syntax tree, one at a
    /// time, in the order of the unit. In the last sweep each kept tree is
    /// dropped after its visit.
    fn sweep(&mut self, last: bool, mut each: impl FnMut(usize, &GoSource, &Syntax)) {
        for at in 0..self.files.len() {
            let taken = match self.files.get_mut(at) {
                Some(file) if last => file.take_kept(),
                _ => None,
            };
            let Some(file) = self.files.get(at) else {
                continue;
            };
            if let Some(syntax) = &taken {
                each(at, file, syntax);
                continue;
            }
            if !file.is_kept() {
                self.parses.set(self.parses.get() + 1);
            }
            if let Some(syntax) = file.syntax() {
                each(at, file, &syntax);
            }
        }
    }

    /// Each file with its syntax tree; the unit keeps its trees, for the
    /// tests of one pattern.
    #[cfg(test)]
    pub(crate) fn each(&self, mut each: impl FnMut(usize, &GoSource, &Syntax)) {
        for (at, file) in self.files.iter().enumerate() {
            if !file.is_kept() {
                self.parses.set(self.parses.get() + 1);
            }
            if let Some(syntax) = file.syntax() {
                each(at, file, &syntax);
            }
        }
    }

    /// How many times a file of the unit was parsed again, for the tests.
    #[cfg(test)]
    pub(crate) fn parses(&self) -> usize {
        self.parses.get()
    }
}

/// The searches of all the patterns in one Go package. The reader makes
/// them before it reads the files of the package, and gives each tree to
/// them for the first sweep while it holds the tree (05a, "The memory of
/// the reader").
pub(crate) struct Searches {
    searches: Vec<Box<dyn GoSearch>>,
}

impl Default for Searches {
    fn default() -> Self {
        Searches {
            searches: PATTERNS
                .iter()
                .map(|pattern| pattern.search(Budget::default()))
                .collect(),
        }
    }
}

impl Searches {
    /// The searches after the first sweep on each file of the unit, for
    /// the tests.
    #[cfg(test)]
    pub(crate) fn of(unit: &GoUnit) -> Self {
        let mut searches = Searches::default();
        unit.each(|at, file, syntax| searches.first(at, &file.path, syntax));
        searches
    }

    /// The first sweep, on the file at this index of the unit.
    pub(crate) fn first(&mut self, at: usize, path: &str, syntax: &Syntax) {
        for search in &mut self.searches {
            if search.sweeps() > 0 {
                search.file(0, at, path, syntax);
            }
        }
    }
}

/// The entry points of the patterns of the unit's libraries, and the
/// entries of the cases that a pattern cannot read. The first sweep of
/// the searches ran while the reader read the files.
pub(crate) fn apply(unit: &mut GoUnit, searches: Searches) -> (Vec<EntryPoint>, Vec<NotLookedFor>) {
    let (used, searches): (Vec<&dyn GoPattern>, Vec<Box<dyn GoSearch>>) = PATTERNS
        .iter()
        .copied()
        .zip(searches.searches)
        .filter(|(pattern, _)| {
            pattern.library().is_none_or(|accept| {
                unit.files
                    .iter()
                    .any(|file| file.imports.iter().any(|path| accept(path)))
            })
        })
        .unzip();
    let mut entry_points = Vec::new();
    let mut entries = Vec::new();
    for (pattern, (found, budget)) in used.iter().zip(finish(unit, searches, 1)) {
        entries.extend(found.entries);
        if let Some(first) = unit.files.first() {
            entries.extend(budget.entry(pattern.id(), Place::file(&first.path)));
        }
        for item in found.items {
            if let Listed::Entry(entry) = pattern.gives().listed(pattern.id(), item) {
                entry_points.push(entry);
            }
        }
    }
    (entry_points, entries)
}

/// Runs the patterns on the unit, each sweep from the first, for the
/// tests.
#[cfg(test)]
pub(crate) fn search_all(
    unit: &mut GoUnit,
    used: &[&dyn GoPattern],
) -> Vec<(PatternFound, Budget)> {
    let searches = used
        .iter()
        .map(|pattern| pattern.search(Budget::default()))
        .collect();
    finish(unit, searches, 0)
}

/// Runs the sweeps of the searches from the sweep `done` on: each sweep
/// goes over the files one time and gives each syntax tree to each
/// search that needs the sweep. So a file is parsed at most one more time
/// for each sweep, whatever the number of patterns.
fn finish(
    unit: &mut GoUnit,
    mut searches: Vec<Box<dyn GoSearch>>,
    done: usize,
) -> Vec<(PatternFound, Budget)> {
    let sweeps = searches
        .iter()
        .map(|search| search.sweeps())
        .max()
        .unwrap_or(0);
    for sweep in 0..sweeps {
        if sweep >= done {
            unit.sweep(sweep + 1 == sweeps, |at, file, syntax| {
                for search in &mut searches {
                    if sweep < search.sweeps() {
                        search.file(sweep, at, &file.path, syntax);
                    }
                }
            });
        }
        for search in &mut searches {
            search.after(sweep);
        }
    }
    searches
        .into_iter()
        .map(|search| search.end(unit))
        .collect()
}

/// A unit made from texts, for the tests: each text is one file.
#[cfg(test)]
pub(crate) fn unit_of(texts: &[(&str, &str)]) -> GoUnit {
    let mut parser = crate::parse::GoParser::new().expect("the grammar loads");
    GoUnit::new(
        texts
            .iter()
            .map(|(path, text)| {
                let (file, _) = parser
                    .parse_with_tree(text.as_bytes())
                    .expect("the test file parses");
                let imports = file.imports.into_iter().filter_map(|i| i.path).collect();
                GoSource::text((*path).to_owned(), imports, (*text).to_owned())
            })
            .collect(),
    )
}

/// The items as sorted lines `<label> <path>:<line>`, then the entries as
/// sorted lines `! <text> <path>:<line>`, for the tests.
#[cfg(test)]
pub(crate) fn lines(found: &PatternFound) -> Vec<String> {
    let place = |place: &ikarita_model::Place| {
        format!(
            "{}:{}",
            place.path,
            place
                .line
                .map_or_else(|| "null".to_owned(), |line| line.to_string())
        )
    };
    let mut items: Vec<String> = found
        .items
        .iter()
        .map(|item| format!("{} {}", item.label, place(&item.place)))
        .collect();
    items.sort();
    let mut entries: Vec<String> = found
        .entries
        .iter()
        .map(|entry| {
            let at = entry
                .place
                .as_ref()
                .map_or_else(|| "null".to_owned(), place);
            format!("! {} {at}", entry.text)
        })
        .collect();
    entries.sort();
    items.extend(entries);
    items
}

#[cfg(test)]
mod tests;
