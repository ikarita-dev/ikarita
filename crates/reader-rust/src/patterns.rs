//! The entry-point patterns of the Rust reader (03c, 04d): each pattern
//! is one small unit with its own example (D79). The reader runs a
//! pattern on each crate with a normal dependency on its library, adds
//! the pattern identifier, and gives each item to its owner: the deepest
//! part that contains its place.

mod askama;
pub(crate) mod clap;
pub(crate) mod handler;
mod owner;
mod rmcp;
mod strip;
mod summary;
mod syntax;
mod tauri;
mod unit;
mod worker;
pub(crate) mod worker_router;

use std::collections::HashSet;

use ikarita_model::{Budget, Gives, Listed, NotLookedFor, PartFact, PatternFound, Place};

use crate::code::CodePath;
use crate::crates::Crate;
use crate::parts::CrateCode;
use crate::source::Sources;

pub(crate) use askama::template_of;
pub(crate) use handler::{RouteHandler, move_routes};
pub(crate) use owner::Owners;
pub(crate) use strip::without_tests;
pub(crate) use summary::{Handlers, Step, Summary, replay};
pub(crate) use syntax::line_of;
pub(crate) use unit::{Origin, RustUnit, UnitFile};

/// One pattern of the Rust reader (03c).
pub(crate) trait RustPattern: Sync {
    /// The identifier, for example `axum-route`.
    fn id(&self) -> &'static str;
    /// What it gives.
    fn gives(&self) -> Gives;
    /// The library that turns it on.
    fn library(&self) -> &'static str;
    /// What the pattern takes from one file, without its test items: at
    /// most what one budget allows, so that it stays small.
    fn summary(&self, path: &str, syntax: &syn::File) -> Summary;
    /// The items and the entries of one crate, from the summary of each
    /// file in the order of the unit. It stops when the budget is at its
    /// end.
    fn found(
        &self,
        _unit: &RustUnit,
        summaries: Vec<Summary>,
        budget: &mut Budget,
    ) -> PatternFound {
        replay(summaries, budget)
    }
    /// As `found`, with the handler path of each item that has one (the
    /// index of the item and the path), for the owner by handler (D365).
    fn found_with_handlers(
        &self,
        unit: &RustUnit,
        summaries: Vec<Summary>,
        budget: &mut Budget,
    ) -> (PatternFound, Handlers) {
        (self.found(unit, summaries, budget), Vec::new())
    }
    /// The items and the entries of one crate, with this pattern alone,
    /// for the tests.
    #[cfg(test)]
    fn find(&self, unit: &RustUnit, budget: &mut Budget) -> PatternFound {
        let mut summaries = Vec::new();
        unit.each(|file| summaries.push(self.summary(file.path, file.syntax)));
        self.found(unit, summaries, budget)
    }
    /// As `find`, with the handler paths, for the tests.
    #[cfg(test)]
    fn find_with_handlers(&self, unit: &RustUnit, budget: &mut Budget) -> (PatternFound, Handlers) {
        let mut summaries = Vec::new();
        unit.each(|file| summaries.push(self.summary(file.path, file.syntax)));
        self.found_with_handlers(unit, summaries, budget)
    }
}

/// The patterns of the Rust reader, in the order of 04d. A new pattern
/// adds one line here (03c). The routes of axum are not in it: they need
/// all the files (33d).
pub(crate) const PATTERNS: [&dyn RustPattern; 6] = [
    &worker::WorkerEvent,
    &worker_router::WorkerRouter,
    &rmcp::RmcpTool,
    &clap::ClapCommand,
    &tauri::TauriCommand,
    &askama::AskamaTemplate,
];

/// The patterns of the crate: each pattern whose library is a normal
/// dependency of the crate, in the order of `PATTERNS`. Only for them the
/// reader takes the summaries of the files of the crate.
pub(crate) fn used(item: &Crate) -> Vec<&'static dyn RustPattern> {
    PATTERNS
        .iter()
        .copied()
        .filter(|pattern| item.normal.contains(pattern.library()))
        .collect()
}

/// Runs each pattern of the crate's libraries on the crate, and adds each
/// item to its owner among `parts`: the parts of this crate, the crate
/// part first. Gives the entries of the cases that a pattern cannot read,
/// and the entry points whose handler is a path.
pub(crate) fn apply(
    item: &Crate,
    code: &CrateCode,
    sources: &mut Sources,
    parts: &mut [PartFact],
) -> (Vec<NotLookedFor>, Vec<RouteHandler>) {
    let used = used(item);
    if used.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let owners = owner::Owners::new(parts);
    let mut unit = unit(item, code, sources, &owners, parts);
    let mut entries = Vec::new();
    let mut listed: Vec<(Place, Listed, Option<CodePath>)> = Vec::new();
    let unit_place = Place::file(parts.first().map_or("", |part| part.code.path.as_str()));
    for (pattern, (found, budget, handlers)) in
        used.iter().zip(search_all_with_handlers(&mut unit, &used))
    {
        entries.extend(found.entries);
        entries.extend(budget.entry(pattern.id(), unit_place.clone()));
        let mut handlers = handlers.into_iter().peekable();
        for (at, item) in found.items.into_iter().enumerate() {
            let handler = handlers
                .next_if(|(index, _)| *index == at)
                .map(|(_, path)| path);
            let place = item.place.clone();
            listed.push((place, pattern.gives().listed(pattern.id(), item), handler));
        }
    }
    let places: Vec<Place> = listed.iter().map(|(place, _, _)| place.clone()).collect();
    let at = owners.owners(&places);
    let mut routes = Vec::new();
    for ((_, listed, handler), at) in listed.into_iter().zip(at) {
        let Some(part) = parts.get_mut(at) else {
            continue;
        };
        match listed {
            Listed::Entry(entry) => {
                if let Some(path) = handler {
                    routes.push(RouteHandler {
                        owner: part.name.clone(),
                        entry: entry.clone(),
                        path,
                    });
                }
                part.entry_points.push(entry);
            }
            Listed::Page(page) => part.pages.push(page),
        }
    }
    (entries, routes)
}

/// Runs the patterns on the unit: each pattern finds its items from the
/// summaries of the files (04b, "The memory of the reader"). A file
/// without summaries is parsed one more time, for all the patterns.
#[cfg(test)]
pub(crate) fn search_all(
    unit: &mut RustUnit,
    used: &[&dyn RustPattern],
) -> Vec<(PatternFound, Budget)> {
    search_all_with_handlers(unit, used)
        .into_iter()
        .map(|(found, budget, _)| (found, budget))
        .collect()
}

/// As `search_all`, with the handler path of each item that has one.
fn search_all_with_handlers(
    unit: &mut RustUnit,
    used: &[&dyn RustPattern],
) -> Vec<(PatternFound, Budget, Handlers)> {
    let lists = unit.summaries(used);
    used.iter()
        .zip(lists)
        .map(|(pattern, summaries)| {
            let mut budget = Budget::default();
            let (found, handlers) = pattern.found_with_handlers(unit, summaries, &mut budget);
            (found, budget, handlers)
        })
        .collect()
}

/// The unit of the crate: each file of its scopes once, with the origin
/// of its summaries, in the order of the stable names of their parts.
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
        let Some(origin) = sources.take_summaries(&path) else {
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
