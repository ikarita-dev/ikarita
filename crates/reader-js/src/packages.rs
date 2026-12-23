//! The packages of the catalog that the Apps declare and the files import,
//! and the environment variables that the files read (21a): the facts
//! that the core joins with the catalog. The reader keeps a fact only for
//! a package that the catalog names, so it never keeps `react`.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{
    Ecosystem, NotLookedFor, PackageFact, Place, ReaderError, StableName, VariableFact, catalog,
};

use crate::apps::{Owner, Source};
use crate::child::Read;
use crate::entries::{ENV_DYNAMIC, NO_ENGINE, PRISMA, entry};
use crate::kinds::{JS_APP, JS_FILE};
use crate::paths::{at_or_below, folder_of, in_folder, upward};
use crate::prisma;
use crate::resolve::{Target, importmap_of};
use crate::run::Run;
use crate::scan::Repo;
use crate::tsconfig::split_package;

/// The npm package of Prisma, whose engine is the provider of a schema.
const PRISMA_CLIENT: &str = "@prisma/client";

/// The facts of the packages and the variables, and their entries.
#[derive(Default)]
pub(crate) struct Found {
    pub packages: Vec<PackageFact>,
    pub variables: Vec<VariableFact>,
    pub entries: Vec<NotLookedFor>,
}

fn internal(error: ikarita_model::NameError) -> ReaderError {
    ReaderError::Internal {
        message: error.to_string(),
    }
}

/// True for a module name that can be a package: not a path, not an
/// address, not a module of a system.
fn is_bare(name: &str) -> bool {
    !(name.starts_with('.') || name.starts_with('/') || name.starts_with('#'))
        && !name.contains(':')
}

/// The facts of a run.
pub(crate) fn found(
    repo: &Repo<'_>,
    run: &Run,
    kept: &BTreeSet<String>,
) -> Result<Found, ReaderError> {
    let mut found = Found::default();
    // The lowest line for each (from, name, declared, file).
    let mut lowest: BTreeMap<(StableName, String, bool, String), PackageFact> = BTreeMap::new();
    let mut keep = |fact: PackageFact| {
        let key = (
            fact.from.clone(),
            fact.name.clone(),
            fact.declared,
            fact.place.path.clone(),
        );
        match lowest.get(&key) {
            Some(old) if old.place <= fact.place => {}
            _ => {
                lowest.insert(key, fact);
            }
        }
    };
    let catalog = catalog();
    for app in run
        .apps
        .list
        .iter()
        .filter(|app| app.source == Source::Package)
    {
        let Some(package) = repo.packages.get(app.folder.as_str()) else {
            continue;
        };
        let from = StableName::of_path(&JS_APP, &app.folder).map_err(internal)?;
        for dep in package.lists[0].iter().chain(&package.lists[3]) {
            if catalog.names(Ecosystem::Npm, &dep.name) {
                keep(PackageFact {
                    from: from.clone(),
                    ecosystem: Ecosystem::Npm,
                    name: dep.name.clone(),
                    declared: true,
                    place: Place::line(&package.path, dep.line),
                    package: dep.name.clone(),
                    variants: Vec::new(),
                    version: dep.version.clone(),
                    manifest: package.path.clone(),
                    schema: None,
                    by_default: false,
                });
            }
        }
    }
    // The pins of `config/importmap.rb` that the catalog names: declared
    // by the App of its `app/javascript` (27e, D420).
    for (rails, map) in &repo.importmaps {
        let javascript = in_folder(rails, "app/javascript");
        let Some(app) = run
            .apps
            .list
            .iter()
            .filter(|app| at_or_below(&app.folder, &javascript))
            .max_by_key(|app| app.folder.len())
        else {
            continue;
        };
        let from = StableName::of_path(&JS_APP, &app.folder).map_err(internal)?;
        let manifest = in_folder(rails, "config/importmap.rb");
        for pin in &map.pins {
            if catalog.names(Ecosystem::Npm, &pin.name) {
                keep(PackageFact {
                    from: from.clone(),
                    ecosystem: Ecosystem::Npm,
                    name: pin.name.clone(),
                    declared: true,
                    place: Place::line(&manifest, pin.line),
                    package: pin.name.clone(),
                    variants: Vec::new(),
                    version: pin.version.clone(),
                    manifest: manifest.clone(),
                    schema: None,
                    by_default: false,
                });
            }
        }
    }
    for path in kept {
        let Owner::App(at) = run.apps.owner(repo, path) else {
            continue;
        };
        let Some(Read::File { file, .. }) = run.reads.get(path) else {
            continue;
        };
        let from = StableName::of_path(&JS_FILE, path).map_err(internal)?;
        let targets = run.resolved.get(path).map_or(&[][..], Vec::as_slice);
        for (import, (target, _)) in file.imports.iter().zip(targets) {
            let name = import.name.split('?').next().unwrap_or_default();
            if *target != Target::Nothing || !is_bare(name) || !catalog.names(Ecosystem::Npm, name)
            {
                continue;
            }
            let (package, _) = split_package(name);
            let declaring = upward(folder_of(path)).find_map(|up| {
                let manifest = repo.packages.get(up)?;
                let dep = manifest
                    .lists
                    .iter()
                    .flatten()
                    .find(|d| d.name == package)?;
                Some((manifest.path.clone(), dep.version.clone()))
            });
            let pinned = || {
                let (rails, map) = importmap_of(repo, &run.apps.list[at].folder)?;
                let pin = map.pin(package)?;
                Some((in_folder(rails, "config/importmap.rb"), pin.version.clone()))
            };
            let Some((manifest, version)) = declaring.or_else(pinned) else {
                continue;
            };
            keep(PackageFact {
                from: from.clone(),
                ecosystem: Ecosystem::Npm,
                name: name.to_owned(),
                declared: false,
                place: Place::line(path, import.line),
                package: package.to_owned(),
                variants: Vec::new(),
                version,
                manifest,
                schema: None,
                by_default: false,
            });
        }
        variables(&mut found, &from, path, file);
    }
    found.packages = lowest.into_values().collect();
    engines(repo, run, &mut found);
    Ok(found)
}

/// The variables of one file: one fact for each name, at its lowest line,
/// and the entry of a name that is not a fixed text.
fn variables(found: &mut Found, from: &StableName, path: &str, file: &crate::parse::JsFile) {
    let mut lines: BTreeMap<&str, u32> = BTreeMap::new();
    for variable in &file.variables {
        let line = lines.entry(&variable.name).or_insert(variable.line);
        *line = (*line).min(variable.line);
    }
    found
        .variables
        .extend(lines.into_iter().map(|(name, line)| VariableFact {
            from: from.clone(),
            name: name.to_owned(),
            place: Place::line(path, line),
        }));
    if let Some(line) = file.env_dynamic {
        found
            .entries
            .push(entry(ENV_DYNAMIC, Some(Place::line(path, line))));
    }
}

/// The Prisma provider of each fact of `@prisma/client`, and the entries
/// of a package that names no engine.
fn engines(repo: &Repo<'_>, run: &Run, found: &mut Found) {
    let catalog = catalog();
    let mut declared: BTreeSet<(usize, String)> = BTreeSet::new();
    for fact in &mut found.packages {
        let Some(at) = app_of(repo, run, fact) else {
            continue;
        };
        if fact.package == PRISMA_CLIENT {
            let schemas = prisma::schemas(&repo.prisma, &run.apps.list[at].folder);
            match prisma::single(&schemas) {
                Some((schema, provider)) => {
                    fact.variants = vec![provider.to_owned()];
                    fact.schema = Some(schema.to_owned());
                }
                None => {
                    let place = schemas
                        .first()
                        .map_or_else(|| fact.place.clone(), |(path, _)| Place::file(path));
                    found.entries.push(entry(PRISMA, Some(place)));
                }
            }
        }
        let rows = catalog.matches(Ecosystem::Npm, &fact.name, &fact.variants);
        if !rows.is_empty() && rows.iter().all(|row| row.target.is_none()) {
            if fact.declared {
                declared.insert((at, fact.package.clone()));
            } else if declared.contains(&(at, fact.package.clone())) {
                continue;
            }
            found
                .entries
                .push(entry(NO_ENGINE, Some(fact.place.clone())));
        }
    }
}

/// The App of a fact: the App itself, or the App of the file.
fn app_of(repo: &Repo<'_>, run: &Run, fact: &PackageFact) -> Option<usize> {
    let path = if fact.declared {
        folder_of(&fact.place.path).to_owned()
    } else {
        fact.place.path.clone()
    };
    if fact.declared {
        return run.apps.list.iter().position(|app| app.folder == path);
    }
    match run.apps.owner(repo, &path) {
        Owner::App(at) => Some(at),
        _ => None,
    }
}
