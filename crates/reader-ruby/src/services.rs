//! The gems of the catalog as services and databases, Active Record and
//! the environment variables (27c, "Gems as services and databases",
//! "Variables"; D408 to D411). The core joins the facts with the catalog
//! (21a).

use std::collections::{BTreeMap, HashMap};

use ikarita_model::{
    AddressFact, Ecosystem, HOST_NOT_FIXED, LocalCallFact, NotLookedFor, PackageFact, PartFact,
    Place, ReaderError, StableName, VariableFact, catalog,
};

use crate::child::{Kind, RbFiles, Read};
use crate::entries::{ENV_DYNAMIC, NO_ENGINE, entry};
use crate::index::Index;
use crate::mail::{ACTION_MAILER, deliveries, is_mailer};
use crate::named;
use crate::parse::{Gem as GemCall, Gemfile, RequireKind};
use crate::paths::{in_folder, is_rb};
use crate::run::Run;
use crate::word::names;

/// The gem of the engine of Active Record (D409).
const ACTIVE_RECORD: &str = "activerecord";

/// What the reader gives for the services.
#[derive(Default)]
pub(crate) struct Services {
    pub packages: Vec<PackageFact>,
    pub variables: Vec<VariableFact>,
    pub entries: Vec<NotLookedFor>,
    /// The local addresses (27c, D441).
    pub local_calls: Vec<LocalCallFact>,
    /// The addresses of the code (22a, 27e, D419).
    pub addresses: Vec<AddressFact>,
}

/// Each distinct `adapter:` of a `config/database.yml` whose value is a
/// plain word, with its first line; a value with `<%` is not read (27c).
pub(crate) fn adapters(source: &str) -> Vec<(String, u32)> {
    let mut found: Vec<(String, u32)> = Vec::new();
    for (line, at) in source.lines().zip(1..) {
        let Some(value) = line.trim_start().strip_prefix("adapter:") else {
            continue;
        };
        let value = value.trim().trim_matches(['"', '\'']);
        let plain = !value.is_empty()
            && value
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if plain && !found.iter().any(|(known, _)| known == value) {
            found.push((value.to_owned(), at));
        }
    }
    found.sort();
    found
}

/// One fact of a gem, before the lowest line is kept.
struct Gem<'a> {
    from: &'a StableName,
    package: &'static str,
    line: u32,
    path: &'a str,
}

/// The services of a run: `own` is the index of the names of each App.
///
/// # Errors
///
/// An error of the read of a file.
pub(crate) fn services(
    repo: &[String],
    run: &Run,
    files: &mut RbFiles,
    parts: &[PartFact],
    own: &[Index],
    apps: &[StableName],
) -> Result<Services, ReaderError> {
    let mut out = Services::default();
    let mut libs: HashMap<&str, Vec<&'static str>> = HashMap::new();
    for (lib, package) in catalog().libs(Ecosystem::Rubygems) {
        libs.entry(lib).or_default().push(package);
    }
    let mut adapters_of: Vec<(Vec<String>, Option<Place>)> = Vec::new();
    let mut mail_of = Vec::new();
    let mut store_of = Vec::new();
    for (at, app) in run.apps.list.iter().enumerate() {
        let path = in_folder(&app.folder, "config/database.yml");
        let found = if repo.binary_search(&path).is_ok() {
            match files.read(&path, Kind::Database)? {
                Read::Adapters(list) => list.clone(),
                _ => Vec::new(),
            }
        } else {
            Vec::new()
        };
        // One line names the engine only when the file has one engine.
        let schema = match found.as_slice() {
            [] => None,
            [(_, line)] => Some(Place::line(&path, *line)),
            _ => Some(Place::file(&path)),
        };
        let found: Vec<String> = found.into_iter().map(|(name, _)| name).collect();
        declared(&mut out, run, at, &apps[at], &found, schema.as_ref());
        adapters_of.push((found, schema));
        mail_of.push(deliveries(repo, &app.folder, files)?);
        store_of.push(named::store(repo, &app.folder, files)?);
    }
    let mut used: BTreeMap<(&StableName, &str), Gem<'_>> = BTreeMap::new();
    let mut variables: BTreeMap<(&StableName, String), (u32, &str)> = BTreeMap::new();
    for part in parts {
        for path in part.own_files.iter().filter(|path| is_rb(path)) {
            let Some(at) = run.apps.owner(path) else {
                continue;
            };
            let all = names(&run.apps, at, true);
            let file = match files.read(path, Kind::Code)? {
                Read::Code { file, .. } => file,
                _ => continue,
            };
            let sign_ins = named::sign_ins(file);
            let mut gems: Vec<(&'static str, u32)> =
                sign_ins.filter(|(gem, _)| all.contains(*gem)).collect();
            for reference in &file.references {
                let name = reference.name.trim_start_matches("::");
                let segments: Vec<&str> = name.split("::").collect();
                // The constant of a gem, unless the code names a class or
                // module of the App below it: `Twilio::Resolver` when the
                // App opens `module Twilio` is the App's own code, while
                // `Twilio::REST::Client` and `Twilio` are the gem.
                let found = (1..=segments.len()).rev().find_map(|end| {
                    let prefix = segments[..end].join("::");
                    let packages = libs.get(prefix.as_str())?;
                    let own_name = (end + 1..=segments.len())
                        .any(|upto| own[at].knows(&segments[..upto].join("::")));
                    (!own_name).then(|| packages.clone())
                });
                for package in found.unwrap_or_default() {
                    // A name such as `ActionMailer::Base.default_url_options`
                    // sends nothing: only a mailer does.
                    if package == ACTION_MAILER {
                        continue;
                    }
                    if package == ACTIVE_RECORD || all.contains(package) {
                        gems.push((package, reference.line));
                    }
                }
            }
            for decl in &file.decls {
                if is_mailer(decl) {
                    gems.push((ACTION_MAILER, decl.line));
                }
            }
            for require in file
                .requires
                .iter()
                .filter(|r| r.kind == RequireKind::Require)
            {
                let gem = require.name.split('/').next().unwrap_or("");
                if let Some(row) = catalog()
                    .packages()
                    .iter()
                    .find(|row| row.ecosystem == Ecosystem::Rubygems && row.package == gem)
                {
                    gems.push((row.package, require.line));
                }
            }
            let gems = gems.into_iter().map(|(gem, line)| (gem, line, path));
            let store = store_of[at].as_ref();
            let store = store.filter(|own| own.chooser == *path && all.contains(own.package));
            let store = store.map(|own| (own.package, own.line, &own.path));
            for (package, line, path) in gems.chain(store) {
                let item = used.entry((&part.name, package)).or_insert(Gem {
                    from: &part.name,
                    package,
                    line,
                    path,
                });
                if line < item.line || (line == item.line && path.as_str() < item.path) {
                    item.line = line;
                    item.path = path;
                }
            }
            out.local_calls
                .extend(file.locals.iter().map(|local| LocalCallFact {
                    from: part.name.clone(),
                    port: local.port,
                    address: local.address.clone(),
                    variable: local.variable.clone(),
                    place: Place::line(path, local.line),
                }));
            out.addresses
                .extend(file.addresses.iter().map(|found| AddressFact {
                    from: part.name.clone(),
                    host: found.host.clone(),
                    request: found.request,
                    variable: None,
                    place: Place::line(path, found.line),
                }));
            if let Some(line) = file.host_dynamic {
                out.entries
                    .push(entry(HOST_NOT_FIXED, Some(Place::line(path, line))));
            }
            for read in &file.env {
                match &read.name {
                    Some(name) => {
                        let item = variables
                            .entry((&part.name, name.clone()))
                            .or_insert((read.line, path));
                        if read.line < item.0 {
                            *item = (read.line, path);
                        }
                    }
                    None => out
                        .entries
                        .push(entry(ENV_DYNAMIC, Some(Place::line(path, read.line)))),
                }
            }
        }
    }
    for gem in used.into_values() {
        let at = run.apps.owner(gem.path).unwrap_or(0);
        let (variants, schema) = if gem.package == ACTIVE_RECORD {
            adapters_of[at].clone()
        } else if gem.package == ACTION_MAILER {
            mail_of[at].clone()
        } else {
            (Vec::new(), None)
        };
        out.packages.push(PackageFact {
            from: gem.from.clone(),
            ecosystem: Ecosystem::Rubygems,
            name: gem.package.to_owned(),
            declared: false,
            place: Place::line(gem.path, gem.line),
            package: gem.package.to_owned(),
            variants,
            version: None,
            manifest: manifest(run, at),
            schema,
            by_default: false,
        });
    }
    // A gem that names no engine by itself, or Active Record with no
    // adapter (21a, D409).
    for fact in &out.packages {
        let rows = catalog().matches(Ecosystem::Rubygems, &fact.name, &fact.variants);
        if rows.iter().any(|row| row.target.is_none()) {
            out.entries.push(entry(NO_ENGINE, Some(fact.place.clone())));
        }
    }
    // One address for each part, host and request, at its lowest place.
    out.addresses.sort();
    out.addresses
        .dedup_by(|b, a| (&a.from, &a.host, a.request) == (&b.from, &b.host, b.request));
    for ((from, name), (line, path)) in variables {
        out.variables.push(VariableFact {
            from: from.clone(),
            name,
            place: Place::line(path, line),
        });
    }
    Ok(out)
}

/// The Gemfile of the App, else its gemspec.
fn manifest(run: &Run, at: usize) -> String {
    let app = &run.apps.list[at];
    app.gemfile
        .clone()
        .or_else(|| app.gemspec.clone())
        .unwrap_or_default()
}

/// The declared facts of one App: each gem of the catalog in its Gemfile
/// in a group other than only `development` and `test`, and each
/// dependency of its gemspec.
fn declared(
    out: &mut Services,
    run: &Run,
    at: usize,
    app: &StableName,
    adapters: &[String],
    schema: Option<&Place>,
) {
    let runtime = names(&run.apps, at, false);
    let mut add = |manifest: &str, gem: &GemCall| {
        if !runtime.contains(&gem.name) || !catalog().names(Ecosystem::Rubygems, &gem.name) {
            return;
        }
        let engine = gem.name == ACTIVE_RECORD;
        out.packages.push(PackageFact {
            from: app.clone(),
            ecosystem: Ecosystem::Rubygems,
            name: gem.name.clone(),
            declared: true,
            place: Place::line(manifest, gem.line),
            package: gem.name.clone(),
            variants: if engine {
                adapters.to_vec()
            } else {
                Vec::new()
            },
            version: gem.version.clone(),
            manifest: manifest.to_owned(),
            schema: schema.filter(|_| engine).cloned(),
            by_default: false,
        });
    };
    let list = &run.apps.list[at];
    if let Some(path) = &list.gemfile
        && let Some(gemfile) = run.apps.gemfiles.get(path)
    {
        let gemfile: &Gemfile = gemfile;
        for gem in &gemfile.gems {
            add(path, gem);
        }
    }
    if let Some(path) = &list.gemspec
        && let Some(spec) = run.apps.gemspecs.get(path)
    {
        for gem in &spec.dependencies {
            add(path, gem);
        }
    }
}
