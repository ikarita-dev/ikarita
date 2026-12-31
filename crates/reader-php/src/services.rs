use std::collections::BTreeSet;

use ikarita_jsonc::yaml;
use ikarita_model::{
    Address, AddressFact, Ecosystem, HOST_NOT_FIXED, LocalCallFact, NotLookedFor, PackageFact,
    PartFact, Place, ReaderError, StableName, VariableFact, address_of, catalog,
};

use crate::apps::Source;
use crate::child::PhpFiles;
use crate::engine::{self, engine, is_yaml, yaml_variables};
use crate::entries::{DEFAULT_ENGINE, ENV_DYNAMIC, NO_ENGINE, PARTIAL, entry};
use crate::kinds::PHP_FILE;
use crate::only_types::asks_a_table;
use crate::parse::PhpFile;
use crate::paths::{at_or_below, file_name, in_folder};
use crate::run::Run;
use crate::used::{Context, Libs, used};

/// The packages whose engine the configuration names (31c, D573).
pub(crate) const DATABASE: [&str; 4] = [
    "laravel/framework",
    "doctrine/orm",
    "doctrine/dbal",
    "cakephp/cakephp",
];
const CAKE: &str = "cakephp/cakephp";
pub(crate) const AWS: &str = "aws/aws-sdk-php";

/// What the reader gives for the services (31c).
#[derive(Default)]
pub(crate) struct Services {
    pub packages: Vec<PackageFact>,
    pub variables: Vec<VariableFact>,
    /// The addresses of the code and of its configuration (31f, D582).
    pub addresses: Vec<AddressFact>,
    pub locals: Vec<LocalCallFact>,
    pub entries: Vec<NotLookedFor>,
    /// The places that only name a type of the database code (33i).
    pub only_types: Vec<Place>,
}

/// The facts of the services of a run. `own` says if a class is in the
/// repository: a package of the repository is no service.
///
/// # Errors
///
/// `ReadFailed` when a configuration file cannot be read.
pub(crate) fn services(
    repo: &[String],
    run: &Run,
    files: &PhpFiles,
    parts: &[PartFact],
    apps: &[StableName],
    own: impl Fn(&str) -> bool,
) -> Result<Services, ReaderError> {
    let mut out = Services::default();
    let libs = Libs::new();
    let mut contexts = Vec::with_capacity(run.apps.list.len());
    for at in 0..run.apps.list.len() {
        contexts.push(Context {
            composer: run.apps.composer(at),
            engine: engine(repo, run, at, files)?,
            manifest: run.apps.list[at].manifest.clone().unwrap_or_default(),
        });
    }
    // The services of AWS that the code of each App names.
    let mut aws: Vec<BTreeSet<String>> = vec![BTreeSet::new(); contexts.len()];
    let mut used_engine: Vec<bool> = vec![false; contexts.len()];
    for part in parts.iter().filter(|p| p.kind.as_str() == PHP_FILE.value) {
        let Some(path) = part.own_files.first() else {
            continue;
        };
        let (Some(file), Some(at)) = (files.code(path), run.apps.owner(path)) else {
            continue;
        };
        for (package, line, variant) in used(&libs, &contexts[at], file, &own) {
            if package == AWS {
                aws[at].extend(variant.clone());
            }
            let engine = &contexts[at].engine;
            let database = DATABASE.contains(&package);
            if database {
                if engine.variants.is_empty() && !used_engine[at] {
                    out.entries
                        .push(entry(NO_ENGINE, Some(Place::line(path, line))));
                }
                used_engine[at] = true;
            }
            if package == CAKE && !asks_a_table(file) {
                out.only_types.push(Place::line(path, line));
            }
            let manifest = &contexts[at].manifest;
            out.packages.push(PackageFact {
                from: part.name.clone(),
                ecosystem: Ecosystem::Packagist,
                name: package.to_owned(),
                declared: false,
                place: Place::line(path, line),
                package: package.to_owned(),
                variants: if database {
                    engine.variants.clone()
                } else {
                    variant.into_iter().collect()
                },
                version: None,
                manifest: if manifest.is_empty() { path } else { manifest }.clone(),
                schema: engine.file.clone().filter(|_| database),
                by_default: database && engine.default.is_some(),
            });
        }
        variables(&mut out, &part.name, path, file);
        addresses(&mut out, &part.name, path, file);
    }
    for (at, context) in contexts.iter().enumerate() {
        declared(&mut out, &apps[at], context, &aws[at]);
        if used_engine[at]
            && let Some(place) = &context.engine.default
        {
            out.entries.push(entry(DEFAULT_ENGINE, Some(place.clone())));
        }
        configuration(&mut out, repo, run, at, &apps[at], files)?;
    }
    // One address for each part, host and request, at its lowest place.
    out.addresses.sort();
    out.addresses
        .dedup_by(|b, a| (&a.from, &a.host, a.request) == (&b.from, &b.host, b.request));
    // One fact for each variable of a part, at its lowest place.
    out.variables.sort();
    out.variables
        .dedup_by(|b, a| (&a.from, &a.name) == (&b.from, &b.name));
    Ok(out)
}

/// The packages of `require` that the catalog knows.
fn declared(out: &mut Services, app: &StableName, context: &Context<'_>, aws: &BTreeSet<String>) {
    let Some(composer) = context.composer else {
        return;
    };
    for required in &composer.require {
        let name = required.name.as_str();
        // A framework is no database: only a file that uses it is.
        let framework = matches!(name, "laravel/framework" | "cakephp/cakephp");
        if framework || !catalog().names(Ecosystem::Packagist, name) {
            continue;
        }
        let database = DATABASE.contains(&name);
        out.packages.push(PackageFact {
            from: app.clone(),
            ecosystem: Ecosystem::Packagist,
            name: name.to_owned(),
            declared: true,
            place: Place::line(&composer.path, required.line),
            package: name.to_owned(),
            variants: match name {
                AWS => aws.iter().cloned().collect(),
                _ if database => context.engine.variants.clone(),
                _ => Vec::new(),
            },
            version: required.version.clone(),
            manifest: composer.path.clone(),
            schema: context.engine.file.clone().filter(|_| database),
            by_default: database && context.engine.default.is_some(),
        });
    }
}

fn variables(out: &mut Services, from: &StableName, path: &str, file: &PhpFile) {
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

/// The variables of the configuration files of an App belong to the App
/// (D574): most frameworks read them only there.
fn configuration(
    out: &mut Services,
    repo: &[String],
    run: &Run,
    at: usize,
    app: &StableName,
    files: &PhpFiles,
) -> Result<(), ReaderError> {
    for path in config_files(repo, run, at) {
        if let Some(file) = files.code(path) {
            variables(out, app, path, file);
            addresses(out, app, path, file);
            if file.partial {
                out.entries.push(entry(PARTIAL, Some(Place::file(path))));
            }
        } else if run.apps.list[at].source == Source::Symfony && is_yaml(path) {
            let text = files.bytes(path, engine::LIMIT)?;
            let found = yaml_variables(&String::from_utf8_lossy(&text));
            out.variables
                .extend(found.into_iter().map(|(name, line)| VariableFact {
                    from: app.clone(),
                    name,
                    place: Place::line(path, line),
                }));
            for (host, line) in clients(&text) {
                out.addresses.push(AddressFact {
                    from: app.clone(),
                    host,
                    request: true,
                    variable: None,
                    place: Place::line(path, line),
                });
            }
        }
    }
    Ok(())
}

/// The hosts of the clients that a file of Symfony declares: `base_uri:`
/// below `scoped_clients:`.
fn clients(text: &[u8]) -> Vec<(String, u32)> {
    fn walk(map: &[yaml::Entry], inside: bool, found: &mut Vec<(String, u32)>) {
        for entry in map {
            match &entry.value {
                yaml::Value::Map(inner) => {
                    walk(inner, inside || entry.key == "scoped_clients", found);
                }
                yaml::Value::Text(text) if inside && entry.key == "base_uri" => {
                    if let Address::Host(host) = address_of(text, true) {
                        found.push((host, entry.line));
                    }
                }
                _ => {}
            }
        }
    }
    let mut found = Vec::new();
    let has = text.windows(14).any(|word| word == b"scoped_clients");
    if let Some(top) = has
        .then(|| yaml::read(&String::from_utf8_lossy(text)))
        .flatten()
    {
        walk(&top, false, &mut found);
    }
    found
}

/// The addresses of one file, for its part or for the App.
fn addresses(out: &mut Services, from: &StableName, path: &str, file: &PhpFile) {
    let place = |line| Place::line(path, line);
    out.addresses
        .extend(file.addresses.iter().map(|found| AddressFact {
            from: from.clone(),
            host: found.host.clone(),
            request: found.request,
            variable: None,
            place: place(found.line),
        }));
    out.locals
        .extend(file.locals.iter().map(|local| LocalCallFact {
            from: from.clone(),
            port: local.port,
            address: local.address.clone(),
            variable: local.variable.clone(),
            place: place(local.line),
        }));
    let open = file
        .host_dynamic
        .map(|line| entry(HOST_NOT_FIXED, Some(place(line))));
    out.entries.extend(open);
}

/// The files of `config/` of an App with a manifest, and of `app/config/`
/// of an older Symfony app, that are no code part.
pub(crate) fn config_files<'r>(
    repo: &'r [String],
    run: &'r Run,
    at: usize,
) -> impl Iterator<Item = &'r String> {
    let app = &run.apps.list[at];
    let folders = [
        in_folder(&app.folder, "config"),
        in_folder(&app.folder, "app/config"),
    ];
    repo.iter().filter(move |path| {
        app.manifest.is_some()
            && !run.kept.contains(*path)
            && run.apps.owner(path) == Some(at)
            && folders.iter().any(|folder| at_or_below(folder, path))
            // This file holds the values of one computer.
            && file_name(path) != "app_local.php"
    })
}
