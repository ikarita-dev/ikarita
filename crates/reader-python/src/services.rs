use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{
    Address, AddressFact, Ecosystem, HOST_NOT_FIXED, ListenFact, LocalCallFact, NotLookedFor,
    PackageFact, Place, ReaderError, StableName, VariableFact, address_of, catalog,
};

use crate::databases::{DATABASE, engine};
use crate::entries::{DEFAULT_ENGINE, ENV_DYNAMIC, NO_ENGINE, entry};
use crate::kinds::PYTHON_APP;
use crate::look::Look;
use crate::manifest::{Manifest, Required};
use crate::parse::{Expr, HOLE, Import, Named, PyFile};
use crate::parts::{Parts, name};
use crate::paths::Repo;
use crate::resolve::{Module, Modules};

/// The packages of AWS: a call names the service (32d).
const AWS: [&str; 2] = ["aioboto3", "boto3"];
/// The packages that load a model from Hugging Face.
const PRETRAINED: [&str; 4] = [
    "diffusers",
    "sentence-transformers",
    "tokenizers",
    "transformers",
];
/// The variant of these packages in the catalog.
const FROM_PRETRAINED: &str = "from-pretrained";
/// Modules of a framework that use the database of another `lib`.
const ALIASES: [(&str, &str); 1] = [("django.contrib.gis.db", "django.db")];

/// What the reader gives for the services (32d).
#[derive(Default)]
pub(crate) struct Services {
    pub packages: Vec<PackageFact>,
    pub variables: Vec<VariableFact>,
    /// The addresses of the code, and the ports of its programs (32g).
    pub addresses: Vec<AddressFact>,
    pub locals: Vec<LocalCallFact>,
    pub listens: Vec<ListenFact>,
    pub entries: Vec<NotLookedFor>,
}

/// The rows of the catalog for Python: the packages of each import name.
struct Libs(HashMap<&'static str, Vec<&'static str>>);

impl Libs {
    fn new() -> Self {
        let mut libs: HashMap<&str, Vec<&'static str>> = HashMap::new();
        for (lib, package) in catalog().libs(Ecosystem::Pypi) {
            let packages = libs.entry(lib).or_default();
            if !packages.contains(&package) {
                packages.push(package);
            }
        }
        Libs(libs)
    }

    /// The packages of the longest `lib` at the start of a dotted name: the
    /// one that the manifest names, else the first.
    fn package(&self, dotted: &str, manifest: Option<&Manifest>) -> Option<&'static str> {
        let dotted = ALIASES
            .iter()
            .find(|(alias, _)| dotted.starts_with(alias))
            .map_or(dotted, |(_, lib)| lib);
        let mut start = dotted;
        loop {
            if let Some(packages) = self.0.get(start) {
                return packages
                    .iter()
                    .find(|package| manifest.is_some_and(|m| m.names(package)))
                    .or_else(|| packages.first())
                    .copied();
            }
            start = start.rsplit_once('.')?.0;
        }
    }
}

/// The dotted names that an import can use of a package.
fn dotted(import: &Import) -> Vec<String> {
    match &import.named {
        Named::Names(names) => names
            .iter()
            .map(|name| format!("{}.{name}", import.module))
            .collect(),
        Named::Module | Named::Star => vec![import.module.clone()],
    }
}

/// The facts of the services of a run.
///
/// # Errors
///
/// `ReadFailed` when a file cannot be read.
pub(crate) fn services(
    repo: &Repo<'_>,
    look: &Look<'_>,
    kept: &[Vec<&str>],
    parts: &Parts,
) -> Result<Services, ReaderError> {
    let (run, files, modules) = (look.run, look.files, look.search.modules);
    let mut out = Services::default();
    let libs = Libs::new();
    for (at, mine) in kept.iter().enumerate() {
        let manifest = run.apps.manifest(at);
        let engine = engine(repo, run, at, mine, files)?;
        let mut aws: BTreeSet<String> = BTreeSet::new();
        let mut uses_engine: Option<Place> = None;
        for path in mine {
            let (Some(file), Some(from)) = (files.code(path), parts.of_file.get(*path)) else {
                continue;
            };
            for ((package, variant), line) in used(&libs, modules, at, path, file, manifest) {
                let database = DATABASE.contains(&package);
                if AWS.contains(&package) {
                    aws.extend(variant.clone());
                }
                let place = Place::line(path, line);
                if database {
                    uses_engine.get_or_insert_with(|| place.clone());
                }
                let named = required(manifest, package);
                out.packages.push(PackageFact {
                    from: from.clone(),
                    ecosystem: Ecosystem::Pypi,
                    name: package.to_owned(),
                    declared: false,
                    place,
                    package: package.to_owned(),
                    variants: if database {
                        engine.variants.clone()
                    } else {
                        let extras = named.map_or(&[][..], |required| &required.extras);
                        variant.iter().chain(extras).cloned().collect()
                    },
                    version: None,
                    manifest: named.map_or_else(|| (*path).to_owned(), |r| r.path.clone()),
                    schema: engine.file.clone().filter(|_| database),
                    by_default: database && engine.default.is_some(),
                });
            }
            variables(&mut out, from, path, file);
            addresses(&mut out, look, from, path, file);
            let app = name(&PYTHON_APP, &run.apps.list[at].folder)?;
            let ports = file.ports.iter();
            out.listens.extend(ports.map(|port| ListenFact {
                app: app.clone(),
                port: *port,
            }));
        }
        if let Some(place) = uses_engine {
            match &engine.default {
                Some(default) => out
                    .entries
                    .push(entry(DEFAULT_ENGINE, Some(default.clone()))),
                None if engine.variants.is_empty() => {
                    out.entries.push(entry(NO_ENGINE, Some(place)));
                }
                None => {}
            }
        }
        let app = name(&PYTHON_APP, &run.apps.list[at].folder)?;
        let list = manifest.map(|m| m.requires.iter().chain(&m.optional));
        for required in list.into_iter().flatten() {
            // Django is no database: only a file that uses it is one.
            let known = catalog().names(Ecosystem::Pypi, &required.name);
            if !known || required.name == "django" || is_sent_later(&required.name) {
                continue;
            }
            let database = DATABASE.contains(&required.name.as_str());
            out.packages.push(PackageFact {
                from: app.clone(),
                ecosystem: Ecosystem::Pypi,
                name: required.name.clone(),
                declared: true,
                place: Place::line(&required.path, required.line),
                package: required.name.clone(),
                variants: if AWS.contains(&required.name.as_str()) {
                    aws.iter().cloned().collect()
                } else if database {
                    engine.variants.clone()
                } else {
                    required.extras.clone()
                },
                version: required.version.clone(),
                manifest: required.path.clone(),
                schema: engine.file.clone().filter(|_| database),
                by_default: database && engine.default.is_some(),
            });
        }
    }
    // One address for each part, host and request, at its lowest place.
    out.addresses.sort();
    out.addresses
        .dedup_by(|b, a| (&a.from, &a.host, a.request) == (&b.from, &b.host, b.request));
    out.listens.sort();
    out.listens.dedup();
    // One fact for each variable of a part, at its lowest place.
    out.variables.sort();
    out.variables
        .dedup_by(|b, a| (&a.from, &a.name) == (&b.from, &b.name));
    Ok(out)
}

/// A package that reaches its service only through a call: the manifest
/// alone says nothing.
fn is_sent_later(package: &str) -> bool {
    PRETRAINED.contains(&package)
}

fn required<'m>(manifest: Option<&'m Manifest>, package: &str) -> Option<&'m Required> {
    let manifest = manifest?;
    manifest
        .requires
        .iter()
        .chain(&manifest.optional)
        .find(|required| required.name == package)
}

/// The packages that one file uses, each at its lowest line, with the
/// variant that the code names.
fn used(
    libs: &Libs,
    modules: &Modules<'_>,
    app: usize,
    path: &str,
    file: &PyFile,
    manifest: Option<&Manifest>,
) -> BTreeMap<(&'static str, Option<String>), u32> {
    let mut found: BTreeMap<(&'static str, Option<String>), u32> = BTreeMap::new();
    let mut add = |package, variant, line: u32| {
        let lowest = found.entry((package, variant)).or_insert(line);
        *lowest = (*lowest).min(line);
    };
    let mut pretrained: Option<&'static str> = None;
    for import in file.imports.iter().filter(|import| import.level == 0) {
        // A module of the repository with the name of a package wins.
        let own = modules
            .module(app, path, import)
            .is_some_and(|(module, _)| matches!(module, Module::File(_)));
        if own {
            continue;
        }
        for dotted in dotted(import) {
            let Some(package) = libs.package(&dotted, manifest) else {
                continue;
            };
            if PRETRAINED.contains(&package) {
                pretrained = pretrained.or(Some(package));
            } else if AWS.contains(&package) {
                for (service, line) in &file.aws {
                    add(package, Some(service.clone()), *line);
                }
            } else {
                add(package, None, import.line);
            }
        }
    }
    if let (Some(package), Some(line)) = (pretrained, file.pretrained) {
        add(package, Some(FROM_PRETRAINED.to_owned()), line);
    }
    found
}

fn variables(out: &mut Services, from: &StableName, path: &str, file: &PyFile) {
    let mut dynamic = None;
    for read in &file.env {
        match &read.name {
            Some(name) => out.variables.push(VariableFact {
                from: from.clone(),
                name: name.clone(),
                place: Place::line(path, read.line),
            }),
            None => dynamic = dynamic.or(Some(read.line)),
        }
    }
    if let Some(line) = dynamic {
        out.entries
            .push(entry(ENV_DYNAMIC, Some(Place::line(path, line))));
    }
}

/// The addresses of one file, and of the settings that its requests name in
/// another file (32g, D636).
fn addresses(out: &mut Services, look: &Look<'_>, from: &StableName, path: &str, file: &PyFile) {
    let place = |line| Place::line(path, line);
    let mut add = |host: String, request, line| {
        out.addresses.push(AddressFact {
            from: from.clone(),
            host,
            request,
            variable: None,
            place: place(line),
        });
    };
    for found in &file.addresses.found {
        add(found.host.clone(), found.request, found.line);
    }
    for (name, line) in &file.addresses.named {
        let text = look.text(path, &Expr::Name(name.clone()), *line);
        let start = text.split(HOLE).next().unwrap_or_default();
        if let Address::Host(host) = address_of(start, start == text) {
            add(host, true, *line);
        }
    }
    let locals = file.addresses.locals.iter();
    out.locals.extend(locals.map(|local| LocalCallFact {
        from: from.clone(),
        port: local.port,
        address: local.address.clone(),
        variable: local.variable.clone(),
        place: place(local.line),
    }));
    let open = file.addresses.open;
    let open = open.map(|line| entry(HOST_NOT_FIXED, Some(place(line))));
    out.entries.extend(open);
}

#[cfg(test)]
mod tests;
