use std::collections::BTreeSet;

use ikarita_model::{
    FOLDER_NOT_FIXED, Fact, FactName, Facts, LeftOutReason, NO_WAY_IN, Place, ReaderError, Station,
};

use crate::apps::Source;

use crate::child::PhpFiles;
use crate::classes::Classes;
use crate::entries::{
    self, CONTAINER, DATA, OPEN_QUERY, OVER_FILES, SERVER_CRON, TEMPLATES, UNREADABLE, entry,
};
use crate::entry_points;
use crate::keep::{Plan, by_folder, is_built};
use crate::kinds::{PHP_APP, PHP_FILE};
use crate::lines::lines;
use crate::parts::{name, parts};
use crate::paths::{folders_below, is_php};
use crate::reads;
use crate::request;
use crate::run::Run;
use crate::services::services;

/// The most kept code files of a repository (31a).
pub(crate) const FILES: usize = 20_000;

/// The facts of a run.
pub(crate) fn facts(
    repo: &[String],
    run: &Run,
    files: &mut PhpFiles,
) -> Result<Facts, ReaderError> {
    let mut list = Vec::new();
    let over = run.kept.iter().nth(FILES);
    list.extend(over.map(|first| entry(OVER_FILES, Some(Place::file(first)))));
    let mut kept: Vec<Vec<&str>> = vec![Vec::new(); run.apps.list.len()];
    for path in run.kept.iter().take(FILES) {
        kept[run.plan[path].app].push(path);
        list.extend(entries::of_file(path, files.reply(path)));
    }
    let mut parts = parts(repo, run, &kept, files)?;
    let mut found = Vec::new();
    for (at, mine) in kept.iter().enumerate() {
        for path in mine {
            let Some(file) = files.code(path) else {
                continue;
            };
            if let Some(line) = file.read_dynamic {
                list.push(entry(FOLDER_NOT_FIXED, Some(Place::line(path, line))));
            }
            found.extend(reads::of_file(repo, run, at, path, file)?);
        }
    }
    let folders = request::add_folders(repo, run, &mut parts)?;
    let entry_points::Found {
        entries,
        jobs,
        passes,
        registered,
    } = entry_points::add(repo, run, &kept, files, &folders, &mut parts)?;
    list.extend(entries);
    let classes = Classes::new(repo, run, &kept, files);
    request::add_stations(run, &kept, files, &classes, &folders, &passes, &mut parts);
    let around = request::layouts(repo, run, files, &classes, &passes);
    let livewire = request::Livewire {
        repo,
        run,
        files,
        classes: &classes,
        registered: &registered,
    };
    let context = request::Context {
        repo,
        run,
        kept: &kept,
        files,
        classes: &classes,
        folders: &folders,
        livewire: &livewire,
    };
    let asked = request::steps(&context, &passes, &around)?;
    let open = asked.open.iter();
    list.extend(open.map(|open| entry(OPEN_QUERY, Some(open.place.clone()))));
    let uses_tables = !asked.tables.is_empty() || !asked.models.is_empty();
    let of_request = request::uses(
        repo,
        run,
        &kept,
        files,
        (&folders, &livewire),
        (&passes, &around),
        &parts,
    )?;
    request::add_components(run, &of_request, &mut parts);
    list.extend(jobs.entries);
    let lines = lines(repo, run, &kept, files)?;
    list.extend(lines.entries);
    for part in &mut parts {
        let bases = part
            .own_files
            .first()
            .and_then(|path| lines.bases.get(path));
        if part.kind.as_str() == PHP_FILE.value
            && let Some(names) = bases
        {
            part.facts.extend(names.iter().map(|name| Fact {
                name: FactName::BaseClass,
                value: name.clone(),
            }));
        }
    }
    for (at, app) in run.apps.list.iter().enumerate() {
        let owner = |path: &str| run.apps.owner(path) == Some(at);
        let known = parts
            .iter()
            .any(|part| part.stations.contains(&Station::WayIn) && owner(&part.code.path));
        if matches!(app.source, Source::Laravel | Source::Cake) && !known {
            let place = app.manifest.as_deref().map(Place::file);
            list.push(entry(NO_WAY_IN, place));
        }
    }
    list.extend(entries::loose(run.loose.iter()));
    list.extend(
        run.apps
            .unreadable
            .iter()
            .map(|path| entry(UNREADABLE, Some(Place::file(path)))),
    );
    if !run.apps.list.is_empty() {
        list.extend([CONTAINER, DATA, TEMPLATES, SERVER_CRON].map(|text| entry(text, None)));
    }
    // The App whose box takes the JavaScript of its folder (31a, D556).
    let hosts = run
        .apps
        .list
        .iter()
        .filter(|app| app.source.is_framework() || app.index.is_some())
        .map(|app| name(&PHP_APP, &app.folder))
        .collect::<Result<Vec<_>, _>>()?;
    let apps = run
        .apps
        .list
        .iter()
        .map(|app| name(&PHP_APP, &app.folder))
        .collect::<Result<Vec<_>, _>>()?;
    let holds = |path: &str| {
        repo.binary_search_by(|file| file.as_str().cmp(path))
            .is_ok()
    };
    let own = |class: &str| {
        run.apps
            .composers
            .values()
            .any(|composer| composer.autoload.file_of(class, holds).is_some())
    };
    let mut services = services(repo, run, files, &parts, &apps, own)?;
    list.extend(services.entries);
    parts.extend(jobs.parts);
    let own_files: BTreeSet<&String> = parts.iter().flat_map(|part| &part.own_files).collect();
    let not_owned = repo
        .iter()
        .filter(|path| !own_files.contains(path) && !request::is_template(run, path))
        .filter(|path| is_not_owned(run, path))
        .cloned()
        .collect();
    let left = repo
        .iter()
        .filter(|path| !own_files.contains(path) && !request::is_template(run, path))
        .filter_map(|path| Some((path.clone(), left_out(run, path)?)))
        .collect();
    let unread = run
        .apps
        .unreadable
        .iter()
        .map(|path| ikarita_model::Unread::file(path))
        .collect();
    // The reader can also know the table of a call on an object of the code, or
    // see a call whose table only the run knows; and a model has a table.
    let asks = asked.tables.iter().map(|own| own.from.path.as_str());
    let open = asked.open.iter().map(|own| own.from.path.as_str());
    let models = asked.models.iter().map(|own| own.path.as_str());
    let asks: BTreeSet<&str> = asks.chain(open).chain(models).collect();
    services
        .only_types
        .retain(|place| !asks.contains(place.path.as_str()));
    let mut facts = Facts {
        only_types: services.only_types,
        unread,
        parts,
        hosts,
        left,
        uses: [lines.uses, jobs.uses, of_request].concat(),
        packages: services.packages,
        variables: services.variables,
        addresses: services.addresses,
        local_calls: services.locals,
        reads: found,
        shown: request::shown(run, &passes),
        steps: asked.steps,
        starts: asked.starts,
        tables: asked.tables,
        model_tables: asked.models,
        open_queries: asked.open,
        tables_made: if uses_tables {
            request::tables_made(repo, files)
        } else {
            Vec::new()
        },
        functions: asked.functions,
        not_followed: request::not_followed(&context, &apps),
        way_limits: Some(request::way_limits()),
        not_owned,
        not_looked_for: list,
        ..Facts::default()
    };
    facts.sort();
    facts.check_unique_names()?;
    Ok(facts)
}

/// True for a file of an App that the map leaves out: a change of it does
/// not mark a part as changed (D126).
fn is_not_owned(run: &Run, path: &str) -> bool {
    match run.plan.get(path) {
        Some(code) => code.plan != Plan::Kept,
        None => left_out(run, path).is_some(),
    }
}

/// Why the map leaves out a file of an App (33a, D750).
fn left_out(run: &Run, path: &str) -> Option<LeftOutReason> {
    if let Some(code) = run.plan.get(path) {
        return match code.plan {
            Plan::Left(reason) => Some(reason),
            Plan::Kept | Plan::Outside => None,
        };
    }
    let app = &run.apps.list[run.apps.owner(path)?];
    if is_built(app, path) {
        return Some(LeftOutReason::Built);
    }
    (!is_php(path))
        .then(|| by_folder(&folders_below(&app.folder, path)))
        .flatten()
}
