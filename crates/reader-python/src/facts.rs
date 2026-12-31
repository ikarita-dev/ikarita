use std::collections::BTreeSet;

use ikarita_model::{FOLDER_NOT_FIXED, Facts, LeftOutReason, Place, ReaderError};

use crate::apps::{PyFiles, Source};
use crate::entries::{self, FOREIGN, OVER_FILES, SERVER_CRON, STRINGS, UNREADABLE, entry};
use crate::entry_points;
use crate::jobs::jobs;
use crate::keep::{Plan, by_folder, by_path};
use crate::kinds::PYTHON_APP;
use crate::lines::lines;
use crate::look::Look;
use crate::parts::{name, parts};
use crate::paths::{Repo, is_code};
use crate::reads;
use crate::request::{self, request_facts};
use crate::resolve::{Modules, Search};
use crate::run::{Run, packages};
use crate::services::services;

/// The most kept code files of a repository (32e).
pub(crate) const FILES: usize = 20_000;

/// The largest file with SQL or with a command that the reader opens.
const TEXT: usize = 4 << 20;

/// The facts of a run.
pub(crate) fn facts(repo: &Repo<'_>, run: &Run, files: &PyFiles) -> Result<Facts, ReaderError> {
    let mut list = Vec::new();
    let over = run.kept.iter().nth(FILES);
    list.extend(over.map(|first| entry(OVER_FILES, Some(Place::file(first)))));
    let mut kept: Vec<Vec<&str>> = vec![Vec::new(); run.apps.list.len()];
    for path in run.kept.iter().take(FILES) {
        kept[run.plan[path].app].push(path);
        list.extend(entries::of_file(path, files.reply(path)));
    }
    let mut parts = parts(repo, run, &kept, files)?;
    let modules = Modules::new(repo, &run.apps, packages(&run.apps));
    let look = Look {
        search: Search::new(&modules, files),
        files,
        run,
    };
    let (entries, routes, included) = entry_points::add(repo, &look, &kept, &mut parts);
    list.extend(entries);
    let all: Vec<&str> = kept.iter().flatten().copied().collect();
    let read = |path: &str| String::from_utf8(files.bytes(path, TEXT).ok()?).ok();
    let request = request_facts(
        &look,
        &all,
        &routes,
        &included,
        &request::Files {
            all: repo.files,
            read: &read,
        },
        &|path| name(&PYTHON_APP, &run.apps.list[run.plan.get(path)?.app].folder).ok(),
    );
    list.extend(request.entries);
    let jobs = jobs(&look, &kept, &parts)?;
    list.extend(jobs.entries);
    let mut found = Vec::new();
    for (at, mine) in kept.iter().enumerate() {
        for path in mine {
            let (Some(file), Some(from)) = (files.code(path), parts.of_file.get(*path)) else {
                continue;
            };
            let open = file.read_dynamic.map(|line| Place::line(path, line));
            list.extend(open.map(|place| entry(FOLDER_NOT_FIXED, Some(place))));
            found.extend(reads::of_file(&look, repo, (at, mine), from, path, file));
        }
    }
    let lines = lines(repo, run, &kept, files, &parts)?;
    list.extend(lines.entries);
    // A file beside the module of a project that builds Rust code is on no
    // map, as a loose file.
    let beside = run
        .plan
        .iter()
        .filter(|(path, code)| code.plan == Plan::Outside && by_path(repo, ".", path).is_none())
        .map(|(path, _)| path);
    let is_foreign = |path: &&String| files.code(path).is_some_and(|file| file.foreign);
    let (foreign, beside): (Vec<_>, Vec<_>) = beside.partition(is_foreign);
    list.extend(
        foreign
            .iter()
            .map(|path| entry(FOREIGN, Some(Place::file(path)))),
    );
    list.extend(entries::loose(run.loose.iter().chain(beside)));
    list.extend(
        run.apps
            .unreadable
            .iter()
            .map(|path| entry(UNREADABLE, Some(Place::file(path)))),
    );
    if !run.apps.list.is_empty() {
        list.extend([STRINGS, SERVER_CRON].map(|text| entry(text, None)));
    }
    // The Apps whose box takes the JavaScript of their folder (32a, D423).
    let hosts = run
        .apps
        .list
        .iter()
        .filter(|app| app.source != Source::Scripts)
        .map(|app| name(&PYTHON_APP, &app.folder))
        .collect::<Result<Vec<_>, _>>()?;
    let services = services(repo, &look, &kept, &parts)?;
    list.extend(services.entries);
    let mut parts = parts.list;
    parts.extend(jobs.parts);
    let own_files: BTreeSet<&String> = parts.iter().flat_map(|part| &part.own_files).collect();
    let not_owned = repo
        .files
        .iter()
        .filter(|path| !own_files.contains(path) && is_not_owned(repo, run, path))
        .cloned()
        .collect();
    let left = repo
        .files
        .iter()
        .filter_map(|path| Some((path.clone(), left_out(repo, run, path)?)))
        .collect();
    let unread = run
        .apps
        .unreadable
        .iter()
        .map(|path| ikarita_model::Unread::file(path))
        .collect();
    let mut facts = Facts {
        unread,
        parts,
        hosts,
        left,
        uses: lines.uses.into_iter().chain(jobs.uses).collect(),
        packages: services.packages,
        variables: services.variables,
        addresses: services.addresses,
        local_calls: services.locals,
        reads: found,
        listens: services.listens,
        not_owned,
        not_looked_for: list,
        can_reach: !request.starts.is_empty(),
        starts: request.starts,
        ways_in: request.ways_in,
        steps: request.steps,
        tables: request.tables,
        open_queries: request.open_queries,
        tables_made: request.tables_made,
        all_tables: request.all_tables,
        model_tables: request.model_tables,
        only_types: request.only_types,
        passes: request.passes.into_iter().collect(),
        functions: request.functions,
        not_followed: request.not_followed,
        way_limits: request.way_limits,
        ..Facts::default()
    };
    facts.sort();
    facts.check_unique_names()?;
    Ok(facts)
}

/// True for a file of an App that the map leaves out: a change of it does
/// not mark a part as changed (D126).
fn is_not_owned(repo: &Repo<'_>, run: &Run, path: &str) -> bool {
    match run.plan.get(path) {
        Some(code) => code.plan != Plan::Kept,
        None => left_out(repo, run, path).is_some(),
    }
}

/// Why the map leaves out a file of an App (33a, D750).
fn left_out(repo: &Repo<'_>, run: &Run, path: &str) -> Option<LeftOutReason> {
    if let Some(code) = run.plan.get(path) {
        return match code.plan {
            Plan::Left(reason) => Some(reason),
            Plan::Kept | Plan::Outside => None,
        };
    }
    let folder = &run.apps.list[run.apps.owner(path)?].folder;
    (!is_code(path))
        .then(|| by_folder(repo, folder, path))
        .flatten()
}
