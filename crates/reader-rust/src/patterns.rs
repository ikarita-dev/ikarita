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
mod worker;

use std::collections::HashSet;

use ikarita_model::{Budget, Gives, Listed, NotLookedFor, PartFact, PatternFound, Place};

use crate::crates::Crate;
use crate::parts::CrateCode;
use crate::source::Sources;

pub(crate) use strip::without_tests;

/// One pattern of the Rust reader (03c).
pub(crate) trait RustPattern: Sync {
    /// The identifier, for example `axum-route`.
    fn id(&self) -> &'static str;
    /// What it gives.
    fn gives(&self) -> Gives;
    /// The library that turns it on.
    fn library(&self) -> &'static str;
    /// The items and the entries of one crate. It stops when the budget
    /// is at its end.
    fn find(&self, unit: &RustUnit, budget: &mut Budget) -> PatternFound;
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

/// The unit of a Rust pattern: one crate (03c).
pub(crate) struct RustUnit {
    /// The package name, the default name of a clap root (04d).
    pub package: String,
    /// The files of the targets that count that parse, without test files,
    /// in the order of the stable names of their parts, then of their
    /// paths.
    pub files: Vec<RustFile>,
}

/// One parsed file of a unit.
pub(crate) struct RustFile {
    pub path: String,
    /// The syntax tree, without its test items.
    pub syntax: syn::File,
}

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
    let unit = unit(item, code, sources, &owners, parts);
    let mut entries = Vec::new();
    let mut listed: Vec<(Place, Listed)> = Vec::new();
    let unit_place = Place::file(parts.first().map_or("", |part| part.code.path.as_str()));
    for pattern in used {
        let mut budget = Budget::default();
        let found = pattern.find(&unit, &mut budget);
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

/// The unit of the crate: each file of its scopes once, with a syntax
/// tree, in the order of the stable names of their parts.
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
    let mut files: Vec<(&str, RustFile)> = Vec::new();
    for (path, at) in paths.into_iter().zip(owned) {
        let Some(syntax) = sources.take_syntax(&path) else {
            continue;
        };
        let name = parts.get(at).map_or("", |part| part.name.as_str());
        files.push((name, RustFile { path, syntax }));
    }
    files.sort_by(|a, b| (a.0, &a.1.path).cmp(&(b.0, &b.1.path)));
    RustUnit {
        package: item.package.clone(),
        files: files.into_iter().map(|(_, file)| file).collect(),
    }
}

/// A unit made from texts, for the tests: each text is one file, in the
/// order of the list, without its test items.
#[cfg(test)]
pub(crate) fn unit_of(package: &str, texts: &[(&str, &str)]) -> RustUnit {
    RustUnit {
        package: package.to_owned(),
        files: texts
            .iter()
            .map(|(path, text)| RustFile {
                path: (*path).to_owned(),
                syntax: {
                    let (_, syntax) = crate::source::parse_full(text.as_bytes());
                    let mut syntax = syntax.expect("the test file parses");
                    without_tests(&mut syntax);
                    syntax
                },
            })
            .collect(),
    }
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
