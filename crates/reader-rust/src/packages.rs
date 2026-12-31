//! The packages of the catalog that the crates declare and that their
//! code uses, and the environment variables that the code reads (21a):
//! the facts that the core joins with the catalog.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::repo_path::folder_of;
use ikarita_model::{
    AddressFact, Ecosystem, FolderCall, FolderFacts, HOST_NOT_FIXED, NotLookedFor, PackageFact,
    Place, StableName, VariableFact, catalog, folder_facts, not_fixed,
};

use crate::code::{CodePath, ScopeCode, Start};
use crate::crates::{CatalogDependency, Crate};
use crate::dependencies::key_lines;
use crate::only_types::asks;

/// The entry of a database library with no feature of an engine.
pub(crate) const NO_ENGINE: &str = "database packages that do not name their engine";

/// The entry of a variable whose name is not a string literal.
pub(crate) const ENV_DYNAMIC: &str = "environment variables with a name that is not a fixed text";

/// The used packages and the variables of the code, as the walk finds
/// them: the lowest line of each.
#[derive(Default)]
pub(crate) struct Extra {
    /// (from, crate, dependency, file) to the lowest line.
    used: BTreeMap<(StableName, usize, usize, String), u32>,
    /// The ones that ask the service, and do not only name a type of the
    /// library (33i).
    asked: BTreeSet<(StableName, usize, usize, String)>,
    /// (from, name, file) to the lowest line.
    variables: BTreeMap<(StableName, String, String), u32>,
    /// The first line of a name that is not a fixed text, by file.
    dynamic: BTreeMap<String, u32>,
    /// (from, host, request, variable, file) to the lowest line (22a).
    addresses: BTreeMap<(StableName, String, bool, Option<String>, String), u32>,
    /// The first line of an address whose host is not a fixed text, by
    /// file.
    host_dynamic: BTreeMap<String, u32>,
    /// The folders that the code reads or serves, and the entries of the
    /// paths that are not a fixed text (28a).
    folders: Vec<FolderCall>,
    folder_dynamic: BTreeMap<(bool, String), u32>,
}

impl Extra {
    /// A `use` path or a path whose first name is the extern name of a
    /// dependency of the catalog. `alias` is the path of the `use` that gives
    /// the first name of `path`, with the one library it is from.
    pub(crate) fn path(
        &mut self,
        from: &StableName,
        krate: (usize, &Crate),
        (path, alias): (&CodePath, Option<&CodePath>),
        file: &str,
    ) {
        let whole = alias.unwrap_or(path);
        let Some(first) = whole.segments.first() else {
            return;
        };
        if let Some(at) = krate
            .1
            .catalog
            .iter()
            .position(|dep| dep.extern_name == *first)
        {
            let key = (from.clone(), krate.0, at, file.to_owned());
            let package = krate.1.catalog[at].package.as_str();
            let mut all = krate.1.catalog.iter();
            let is_async = all.any(|dep| dep.package == "diesel-async");
            let rest = alias.map_or(&[][..], |_| &path.segments[1..]);
            let names = [&whole.segments[1..], rest].concat();
            if asks(package, &names, is_async) {
                self.asked.insert(key.clone());
            }
            // The line of the `use` is the one of the relation.
            if alias.is_none() {
                let line = self.used.entry(key).or_insert(path.line);
                *line = (*line).min(path.line);
            }
        }
    }

    /// The reads of variables of some code. A method `secret` or `var`
    /// counts only in a crate that uses `worker`.
    pub(crate) fn variables(
        &mut self,
        from: &StableName,
        code: &ScopeCode,
        worker: bool,
        file: &str,
    ) {
        for read in code.variables.iter().filter(|read| worker || !read.method) {
            match &read.name {
                Some(name) => {
                    let key = (from.clone(), name.clone(), file.to_owned());
                    let line = self.variables.entry(key).or_insert(read.line);
                    *line = (*line).min(read.line);
                }
                None => {
                    let line = self.dynamic.entry(file.to_owned()).or_insert(read.line);
                    *line = (*line).min(read.line);
                }
            }
        }
    }

    /// The addresses of some code (22a).
    pub(crate) fn addresses(&mut self, from: &StableName, code: &ScopeCode, file: &str) {
        for found in &code.addresses.addresses {
            let key = (
                from.clone(),
                found.host.clone(),
                found.request,
                found.variable.clone(),
                file.to_owned(),
            );
            let line = self.addresses.entry(key).or_insert(found.line);
            *line = (*line).min(found.line);
        }
        if let Some(at) = code.addresses.host_dynamic {
            let line = self.host_dynamic.entry(file.to_owned()).or_insert(at);
            *line = (*line).min(at);
        }
    }

    /// The folders of some code of a crate (28a, D713): the build starts a
    /// path of `include_str!` at the file and one of `rust-embed` at the
    /// crate. A path of a running program starts where a person or a server
    /// starts it: most often the folder of the workspace or of the crate.
    pub(crate) fn folders(
        &mut self,
        from: &StableName,
        krate: &Crate,
        code: &ScopeCode,
        file: &str,
    ) {
        let root = |folder: &str| if folder.is_empty() { "." } else { folder }.to_owned();
        for found in &code.folders.found {
            let starts = match found.start {
                Start::File => vec![folder_of(file).to_owned()],
                Start::Crate => vec![root(&krate.folder)],
                Start::Run => vec![
                    root(&krate.workspace_root),
                    root(&krate.folder),
                    ".".to_owned(),
                ],
            };
            self.folders.push(FolderCall {
                from: from.clone(),
                file: file.to_owned(),
                line: found.line,
                starts,
                path: found.path.clone(),
                open: found.open,
                used: found.used.clone(),
            });
        }
        let dynamic = [
            (false, code.folders.read_dynamic),
            (true, code.folders.serve_dynamic),
        ];
        for (serves, at) in dynamic {
            if let Some(at) = at {
                let key = (serves, file.to_owned());
                let line = self.folder_dynamic.entry(key).or_insert(at);
                *line = (*line).min(at);
            }
        }
    }

    /// The facts of the folders, and the entries of the paths that the map
    /// cannot know.
    pub(crate) fn folder_facts(&mut self, files: &[String]) -> FolderFacts {
        let mut facts = folder_facts(files, &std::mem::take(&mut self.folders));
        let dynamic = std::mem::take(&mut self.folder_dynamic);
        facts.entries.extend(
            dynamic
                .iter()
                .map(|((serves, file), line)| not_fixed(*serves, file, *line)),
        );
        facts
    }

    /// The address facts, and the entries of a host that is not a fixed
    /// text.
    pub(crate) fn address_facts(&mut self) -> (Vec<AddressFact>, Vec<NotLookedFor>) {
        let facts = std::mem::take(&mut self.addresses)
            .into_iter()
            .map(
                |((from, host, request, variable, file), line)| AddressFact {
                    from,
                    host,
                    request,
                    variable,
                    place: Place::line(&file, line),
                },
            )
            .collect();
        let entries = std::mem::take(&mut self.host_dynamic)
            .into_iter()
            .map(|(file, line)| NotLookedFor {
                text: HOST_NOT_FIXED.to_owned(),
                place: Some(Place::line(&file, line)),
            })
            .collect();
        (facts, entries)
    }

    /// The places that only name a type of a library.
    pub(crate) fn only_types(&self) -> Vec<Place> {
        let used = self.used.iter();
        let types = used.filter(|(key, _)| !self.asked.contains(*key));
        types
            .map(|(key, line)| Place::line(&key.3, *line))
            .collect()
    }

    /// The facts and the entries.
    pub(crate) fn finish(
        self,
        crates: &[Crate],
    ) -> (Vec<PackageFact>, Vec<VariableFact>, Vec<NotLookedFor>) {
        let packages = self
            .used
            .into_iter()
            .filter_map(|((from, krate, at, file), line)| {
                let item = crates.get(krate)?;
                let dep = item.catalog.get(at)?;
                Some(fact(from, item, dep, false, Place::line(&file, line)))
            })
            .collect();
        let variables = self
            .variables
            .into_iter()
            .map(|((from, name, file), line)| VariableFact {
                from,
                name,
                place: Place::line(&file, line),
            })
            .collect();
        let entries = self
            .dynamic
            .into_iter()
            .map(|(file, line)| NotLookedFor {
                text: ENV_DYNAMIC.to_owned(),
                place: Some(Place::line(&file, line)),
            })
            .collect();
        (packages, variables, entries)
    }
}

fn fact(
    from: StableName,
    item: &Crate,
    dep: &CatalogDependency,
    declared: bool,
    place: Place,
) -> PackageFact {
    PackageFact {
        from,
        ecosystem: Ecosystem::Crates,
        name: dep.package.clone(),
        declared,
        place,
        package: dep.package.clone(),
        variants: dep.features.clone(),
        version: dep.version.clone(),
        manifest: item.manifest.clone(),
        schema: None,
        by_default: false,
    }
}

/// The declared facts of the crates, with the line of each key in
/// `Cargo.toml`, and the entry of a database library that names no
/// engine. `names` holds the stable name of each crate.
pub(crate) fn declared(
    crates: &[Crate],
    names: &[StableName],
    read: &dyn Fn(&str) -> Option<String>,
) -> (Vec<PackageFact>, Vec<NotLookedFor>) {
    let mut facts = Vec::new();
    let mut entries = Vec::new();
    for (item, name) in crates.iter().zip(names) {
        if item.catalog.is_empty() {
            continue;
        }
        let lines = read(&item.manifest)
            .map(|text| key_lines(&text))
            .unwrap_or_default();
        for dep in &item.catalog {
            let place = Place {
                path: item.manifest.clone(),
                line: lines.get(&dep.key).copied(),
            };
            let rows = catalog().matches(Ecosystem::Crates, &dep.package, &dep.features);
            if !rows.is_empty() && rows.iter().all(|row| row.target.is_none()) {
                entries.push(NotLookedFor {
                    text: NO_ENGINE.to_owned(),
                    place: Some(place.clone()),
                });
            }
            facts.push(fact(name.clone(), item, dep, true, place));
        }
    }
    (facts, entries)
}
