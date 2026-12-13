//! The entry-point patterns of the Go reader (03c, 05c): each pattern is
//! one small unit with its own example (D79). The unit is one Go package:
//! its built files that parse and have the name of the package. The owner
//! of each entry point is the Go package.

pub(crate) mod chi;
pub(crate) mod cobra;
pub(crate) mod net_http;
mod node;
mod receiver;

pub(crate) use node::is_library;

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
    /// The items and the entries of one Go package. It stops when the
    /// budget is at its end.
    fn find(&self, unit: &GoUnit, budget: &mut Budget) -> PatternFound;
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
    /// The files, in byte order of path.
    pub files: Vec<GoSource>,
}

/// One parsed file of a unit.
pub(crate) struct GoSource {
    pub path: String,
    pub syntax: Syntax,
    /// The import paths of the file.
    pub imports: Vec<String>,
}

impl GoSource {
    /// The local names of the imports of the file whose path is accepted.
    pub(crate) fn names(&self, accept: fn(&str) -> bool) -> Vec<String> {
        node::local_names(&self.syntax.tree, &self.syntax.source, accept)
    }
}

/// The entry points of the patterns of the unit's libraries, and the
/// entries of the cases that a pattern cannot read.
pub(crate) fn apply(unit: &GoUnit) -> (Vec<EntryPoint>, Vec<NotLookedFor>) {
    let mut entry_points = Vec::new();
    let mut entries = Vec::new();
    for pattern in PATTERNS {
        let on = pattern.library().is_none_or(|accept| {
            unit.files
                .iter()
                .any(|file| file.imports.iter().any(|path| accept(path)))
        });
        if !on {
            continue;
        }
        let mut budget = Budget::default();
        let found = pattern.find(unit, &mut budget);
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

/// A unit made from texts, for the tests: each text is one file.
#[cfg(test)]
pub(crate) fn unit_of(texts: &[(&str, &str)]) -> GoUnit {
    let mut parser = crate::parse::GoParser::new().expect("the grammar loads");
    GoUnit {
        files: texts
            .iter()
            .map(|(path, text)| {
                let (file, syntax) = parser
                    .parse_with_tree(text.as_bytes())
                    .expect("the test file parses");
                GoSource {
                    path: (*path).to_owned(),
                    syntax,
                    imports: file.imports.into_iter().filter_map(|i| i.path).collect(),
                }
            })
            .collect(),
    }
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
