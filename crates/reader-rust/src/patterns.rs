//! The entry-point patterns of the Rust reader (03c, 04d): each pattern
//! is one small unit with its own example (D79). The reader runs a
//! pattern on each crate with a normal dependency on its library, adds
//! the pattern identifier, and gives each item to its owner: the deepest
//! part that contains its place.

mod askama;
pub(crate) mod axum;
pub(crate) mod clap;
mod owner;
mod rmcp;
mod strip;
mod syntax;
mod tauri;
mod unit;
mod worker;

use std::collections::HashSet;

use ikarita_model::{Budget, Gives, Listed, NotLookedFor, PartFact, PatternFound, Place};

use crate::crates::Crate;
use crate::parts::CrateCode;
use crate::source::Sources;

pub(crate) use strip::without_tests;
pub(crate) use unit::{Origin, RustFile, RustUnit, UnitFile};

/// One pattern of the Rust reader (03c).
pub(crate) trait RustPattern: Sync {
    /// The identifier, for example `axum-route`.
    fn id(&self) -> &'static str;
    /// What it gives.
    fn gives(&self) -> Gives;
    /// The library that turns it on.
    fn library(&self) -> &'static str;
    /// A new search of the pattern in one crate, with its budget.
    fn search(&self, budget: Budget) -> Box<dyn Search>;
    /// The items and the entries of one crate, with this pattern alone,
    /// for the tests. It stops when the budget is at its end.
    #[cfg(test)]
    fn find(&self, unit: &RustUnit, budget: &mut Budget) -> PatternFound {
        let mut search = self.search(std::mem::take(budget));
        unit.each(|file| search.file(file));
        let (found, left) = search.end(unit);
        *budget = left;
        found
    }
}

/// The search of one pattern in one crate. It sees the files of the unit
/// one at a time, in the order of the unit, while their syntax trees are
/// alive; then it ends with what it found and what is left of its budget.
pub(crate) trait Search {
    fn file(&mut self, file: &RustFile<'_>);
    fn end(self: Box<Self>, unit: &RustUnit) -> (PatternFound, Budget);
}

/// What a pattern does with one file on its own: the path, the tree,
/// what the pattern found so far, and its budget.
pub(crate) type FileVisit = fn(&str, &syn::File, &mut PatternFound, &mut Budget);

/// The search of a pattern that reads each file on its own.
pub(crate) struct EachFile {
    found: PatternFound,
    budget: Budget,
    visit: FileVisit,
}

impl EachFile {
    pub(crate) fn boxed(budget: Budget, visit: FileVisit) -> Box<dyn Search> {
        Box::new(EachFile {
            found: PatternFound::default(),
            budget,
            visit,
        })
    }
}

impl Search for EachFile {
    fn file(&mut self, file: &RustFile<'_>) {
        (self.visit)(file.path, file.syntax, &mut self.found, &mut self.budget);
    }

    fn end(self: Box<Self>, _: &RustUnit) -> (PatternFound, Budget) {
        (self.found, self.budget)
    }
}

/// The patterns of the Rust reader, in the order of 04d. A new pattern
/// adds one line here (03c).
pub(crate) const PATTERNS: [&dyn RustPattern; 6] = [
    &axum::AxumRoute,
    &worker::WorkerEvent,
    &rmcp::RmcpTool,
    &clap::ClapCommand,
    &tauri::TauriCommand,
    &askama::AskamaTemplate,
];

/// True when the crate has a normal dependency on the library of a
/// pattern: only then the reader keeps the syntax trees of its files.
pub(crate) fn uses_a_pattern(item: &Crate) -> bool {
    PATTERNS
        .iter()
        .any(|pattern| item.normal.contains(pattern.library()))
}

/// Runs each pattern of the crate's libraries on the crate, and adds each
/// item to its owner among `parts`: the parts of this crate, the crate
/// part first. Gives the entries of the cases that a pattern cannot read.
pub(crate) fn apply(
    item: &Crate,
    code: &CrateCode,
    sources: &mut Sources,
    parts: &mut [PartFact],
) -> Vec<NotLookedFor> {
    let used: Vec<&dyn RustPattern> = PATTERNS
        .iter()
        .copied()
        .filter(|pattern| item.normal.contains(pattern.library()))
        .collect();
    if used.is_empty() {
        return Vec::new();
    }
    let owners = owner::Owners::new(parts);
    let mut unit = unit(item, code, sources, &owners, parts);
    let mut entries = Vec::new();
    let mut listed: Vec<(Place, Listed)> = Vec::new();
    let unit_place = Place::file(parts.first().map_or("", |part| part.code.path.as_str()));
    for (pattern, (found, budget)) in used.iter().zip(search_all(&mut unit, &used)) {
        entries.extend(found.entries);
        entries.extend(budget.entry(pattern.id(), unit_place.clone()));
        listed.extend(found.items.into_iter().map(|item| {
            let place = item.place.clone();
            (place, pattern.gives().listed(pattern.id(), item))
        }));
    }
    let places: Vec<Place> = listed.iter().map(|(place, _)| place.clone()).collect();
    let at = owners.owners(&places);
    for ((_, listed), at) in listed.into_iter().zip(at) {
        let Some(part) = parts.get_mut(at) else {
            continue;
        };
        match listed {
            Listed::Entry(entry) => part.entry_points.push(entry),
            Listed::Page(page) => part.pages.push(page),
        }
    }
    entries
}

/// Runs the patterns on the unit in one sweep over its files: each syntax
/// tree goes to each pattern while it is alive, then it is dropped (04b,
/// "The memory of the reader"). So a file is parsed at most one more time
/// for the patterns, whatever the number of patterns.
pub(crate) fn search_all(
    unit: &mut RustUnit,
    used: &[&dyn RustPattern],
) -> Vec<(PatternFound, Budget)> {
    let mut searches: Vec<Box<dyn Search>> = used
        .iter()
        .map(|pattern| pattern.search(Budget::default()))
        .collect();
    unit.visit(|file| {
        for search in &mut searches {
            search.file(file);
        }
    });
    searches
        .into_iter()
        .map(|search| search.end(unit))
        .collect()
}

/// The unit of the crate: each file of its scopes once, with the origin
/// of its syntax tree, in the order of the stable names of their parts.
fn unit(
    item: &Crate,
    code: &CrateCode,
    sources: &mut Sources,
    owners: &owner::Owners,
    parts: &[PartFact],
) -> RustUnit {
    let mut seen = HashSet::new();
    let paths: Vec<String> = code
        .targets
        .iter()
        .flat_map(|target| &target.scopes)
        .map(|scope| scope.file.clone())
        .filter(|path| seen.insert(path.clone()))
        .collect();
    let places: Vec<Place> = paths.iter().map(|path| Place::file(path)).collect();
    let owned = owners.owners(&places);
    let mut files: Vec<(&str, UnitFile)> = Vec::new();
    for (path, at) in paths.into_iter().zip(owned) {
        let Some(origin) = sources.take_syntax(&path) else {
            continue;
        };
        let name = parts.get(at).map_or("", |part| part.name.as_str());
        files.push((name, UnitFile { path, origin }));
    }
    files.sort_by(|a, b| (a.0, &a.1.path).cmp(&(b.0, &b.1.path)));
    let files = files.into_iter().map(|(_, file)| file).collect();
    RustUnit::new(item.package.clone(), files)
}

/// A unit made from texts, for the tests: each text is one file, in the
/// order of the list, without its test items.
#[cfg(test)]
pub(crate) fn unit_of(package: &str, texts: &[(&str, &str)]) -> RustUnit {
    let files = texts
        .iter()
        .map(|(path, text)| {
            let (_, syntax) = crate::source::parse_full(text.as_bytes());
            assert!(syntax.is_some(), "the test file parses");
            UnitFile {
                path: (*path).to_owned(),
                origin: Origin::Text((*text).to_owned()),
            }
        })
        .collect();
    RustUnit::new(package.to_owned(), files)
}

/// The items of a pattern as sorted lines `<label> <path>:<line>`, then
/// its entries as sorted lines `! <text> <path>:<line>`, for the tests.
#[cfg(test)]
pub(crate) fn lines(found: &PatternFound) -> Vec<String> {
    let place = |place: &Place| {
        format!(
            "{}:{}",
            place.path,
            place
                .line
                .map_or_else(|| "null".to_owned(), |line| line.to_string())
        )
    };
    let mut lines: Vec<String> = found
        .items
        .iter()
        .map(|item| format!("{} {}", item.label, place(&item.place)))
        .collect();
    lines.sort();
    let mut entries: Vec<String> = found
        .entries
        .iter()
        .map(|entry| {
            format!(
                "! {} {}",
                entry.text,
                entry
                    .place
                    .as_ref()
                    .map_or_else(|| "null".to_owned(), place)
            )
        })
        .collect();
    entries.sort();
    lines.extend(entries);
    lines
}

#[cfg(test)]
mod tests;
