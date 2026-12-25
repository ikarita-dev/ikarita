//! The facts of a run (27a to 27c): the parts, the relations of the
//! `require` lines, of the constants and of the gems of the repository,
//! the files that are not owned, and what the map did not look for.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_jsonc::inflect::Inflections;
use ikarita_model::{
    Fact, FactKind, FactName, Facts, LeftOutReason, NotLookedFor, Place, ReaderError, UsesFact,
    UsesTarget,
};

use crate::associations;
use crate::child::{Kind, RbFiles, Read};
use crate::entries::{self, ANCESTORS, IN_CODE, NOT_HELD, OVER_FILES, UNREADABLE, entry};
use crate::entry_points;
use crate::index::{Index, roots};
use crate::inflections;
use crate::keep::{Plan, by_folder};
use crate::kinds::{RUBY_APP, RUBY_FILE};
use crate::parts::{name, parts};
use crate::paths::{folders_below, in_folder, is_rb};
use crate::rails::is_app_base;
use crate::request;
use crate::run::Run;
use crate::word::{is_gem, is_rails};

/// The most kept code files of a repository (27a).
pub(crate) const FILES: usize = 20_000;

/// The lowest line of each relation of one fact from one file, with the
/// name of its first item.
type Lowest = BTreeMap<(String, String), (u32, Option<String>)>;

fn add(lowest: &mut Lowest, from: &str, to: &str, line: u32, name: Option<&str>) {
    if from == to {
        return;
    }
    let item = lowest
        .entry((from.to_owned(), to.to_owned()))
        .or_insert((line, name.map(str::to_owned)));
    if line < item.0 {
        *item = (line, name.map(str::to_owned));
    }
}

fn uses(lowest: Lowest, fact: FactKind) -> Result<Vec<UsesFact>, ReaderError> {
    lowest
        .into_iter()
        .map(|((from, to), (line, found))| {
            Ok(UsesFact {
                from: name(&RUBY_FILE, &from)?,
                target: UsesTarget::Part(name(&RUBY_FILE, &to)?),
                fact,
                name: found,
                place: Place::line(&from, line),
            })
        })
        .collect()
}

/// The inflection rules of each App: the defaults, and the calls of
/// `config/initializers/inflections.rb` of a Rails app (27e).
fn inflections(
    repo: &[String],
    run: &Run,
    files: &mut RbFiles,
    list: &mut Vec<NotLookedFor>,
) -> Result<Vec<Inflections>, ReaderError> {
    let mut all = Vec::with_capacity(run.apps.list.len());
    for (at, app) in run.apps.list.iter().enumerate() {
        let path = in_folder(&app.folder, "config/initializers/inflections.rb");
        let rails = is_rails(run.words[at].word);
        if !rails || repo.binary_search(&path).is_err() {
            all.push(Inflections::default());
            continue;
        }
        match files.read(&path, Kind::Dsl)? {
            Read::Dsl(file) => {
                let (rules, entries) = inflections::read(&path, file);
                list.extend(entries);
                all.push(rules);
            }
            _ => all.push(Inflections::default()),
        }
    }
    Ok(all)
}

/// The facts of a run.
pub(crate) fn facts(repo: &[String], run: &Run, files: &mut RbFiles) -> Result<Facts, ReaderError> {
    let mut list: Vec<NotLookedFor> = Vec::new();
    let over = run.kept.iter().nth(FILES).cloned();
    list.extend(over.map(|first| entry(OVER_FILES, Some(Place::file(&first)))));
    let kept: BTreeSet<&str> = run.kept.iter().take(FILES).map(String::as_str).collect();
    let mut by_app: Vec<Vec<&str>> = vec![Vec::new(); run.apps.list.len()];
    for path in &kept {
        by_app[run.plan[*path].app].push(path);
    }
    let roots: Vec<Vec<String>> = run
        .apps
        .list
        .iter()
        .enumerate()
        .map(|(at, app)| {
            let word = run.words[at].word;
            roots(&app.folder, is_rails(word), is_gem(word), &by_app[at])
        })
        .collect();
    let mut own: Vec<Index> = Vec::with_capacity(run.apps.list.len());
    for (at, mine) in by_app.iter().enumerate() {
        let mut index = Index::default();
        for path in mine {
            index.add_path(&roots[at], path);
            for decl in files
                .code(path)
                .map(|file| file.decls.as_slice())
                .unwrap_or_default()
            {
                index.add_declared(&decl.name, path);
            }
        }
        own.push(index);
    }
    let rules = inflections(repo, run, files, &mut list)?;
    let mut constants = Lowest::new();
    let mut bases: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut imports = Lowest::new();
    let mut reads = Vec::new();
    for (at, mine) in by_app.iter().enumerate() {
        let mut index = own[at].clone();
        for dep in &run.deps[at] {
            index.extend(&own[dep.to]);
        }
        let rails = is_rails(run.words[at].word);
        for path in mine {
            list.extend(entries::of_file(path, files.reply(path)));
            let Some(file) = files.code(path) else {
                continue;
            };
            reads.extend(crate::folders::reads(repo, run, at, path, file)?);
            if rails && associations::is_model(&run.apps.list[at].folder, path) {
                for line in associations::lines(file, &index, &rules[at]) {
                    if kept.contains(line.to) {
                        add(&mut constants, path, line.to, line.line, Some(&line.name));
                    }
                }
            }
            for reference in &file.references {
                let nesting = &file.nestings[reference.nesting as usize];
                if let Some(to) = index.resolve(&reference.name, nesting)
                    && kept.contains(to)
                {
                    // The base class of the app itself gets no line, only
                    // a fact on the card (D424).
                    let base = is_app_base(&reference.name)
                        && file.decls.iter().any(|decl| {
                            decl.line == reference.line
                                && decl.superclass.as_deref() == Some(reference.name.as_str())
                        });
                    if base {
                        bases
                            .entry((*path).to_owned())
                            .or_default()
                            .insert(reference.name.clone());
                        continue;
                    }
                    add(
                        &mut constants,
                        path,
                        to,
                        reference.line,
                        Some(&reference.name),
                    );
                }
            }
        }
    }
    for reached in &run.requires {
        match &reached.to {
            Some(to) if kept.contains(reached.from.as_str()) && kept.contains(to.as_str()) => {
                add(&mut imports, &reached.from, to, reached.line, None);
            }
            None if kept.contains(reached.from.as_str()) => {
                list.push(entry(
                    NOT_HELD,
                    Some(Place::line(&reached.from, reached.line)),
                ));
            }
            _ => {}
        }
    }
    let mut all = uses(imports, FactKind::Import)?;
    all.extend(uses(constants, FactKind::Constant)?);
    for (at, deps) in run.deps.iter().enumerate() {
        for dep in deps {
            all.push(UsesFact {
                from: name(&RUBY_APP, &run.apps.list[at].folder)?,
                target: UsesTarget::Part(name(&RUBY_APP, &run.apps.list[dep.to].folder)?),
                fact: FactKind::PackageDependency,
                name: None,
                place: Place::line(&dep.manifest, dep.line),
            });
        }
    }
    let mut parts = parts(repo, run, &by_app, &roots, files)?;
    let context = entry_points::Context {
        repo,
        run,
        kept: &kept,
        own: &own,
        rules: &rules,
    };
    parts.extend(crate::folders::static_folders(repo, run)?);
    let folders = request::add_folders(repo, run, &mut parts)?;
    let found = entry_points::add(&context, files, &mut parts)?;
    list.extend(found.entries);
    let of_request = request::lines(repo, files, &folders, &found.pages, &found.answers, &parts)?;
    request::add_stations(
        files,
        &by_app,
        &folders,
        &found.pages,
        &found.answers,
        &of_request,
        &mut parts,
    );
    list.extend(entries::no_way_in(run, &parts));
    all.extend(of_request.uses);
    for part in &mut parts {
        let found = part.own_files.first().and_then(|path| bases.get(path));
        if part.kind.as_str() == RUBY_FILE.value
            && let Some(names) = found
        {
            part.facts.extend(names.iter().map(|value| Fact {
                name: FactName::BaseClass,
                value: value.clone(),
            }));
        }
    }
    let rails: Vec<&String> = run
        .apps
        .list
        .iter()
        .zip(&run.words)
        .filter(|(_, words)| is_rails(words.word))
        .map(|(app, _)| &app.folder)
        .collect();
    let hosts = rails
        .iter()
        .map(|folder| name(&RUBY_APP, folder))
        .collect::<Result<Vec<_>, _>>()?;
    let folder_words = rails
        .iter()
        .flat_map(|folder| crate::rails::folder_words(folder))
        .collect();
    list.extend(entries::loose(run.loose.iter()));
    list.extend(
        run.apps
            .unreadable
            .iter()
            .map(|path| entry(UNREADABLE, Some(Place::file(path)))),
    );
    for (path, gemfile) in &run.apps.gemfiles {
        if run
            .apps
            .list
            .iter()
            .any(|app| app.gemfile.as_ref() == Some(path))
        {
            list.extend(
                gemfile
                    .in_code
                    .iter()
                    .map(|line| entry(IN_CODE, Some(Place::line(path, *line)))),
            );
        }
    }
    if !run.apps.list.is_empty() {
        list.push(entry(ANCESTORS, None));
    }
    let own_files: BTreeSet<&String> = parts
        .iter()
        .flat_map(|part| part.own_files.iter())
        .collect();
    let mut not_owned: Vec<String> = run
        .plan
        .iter()
        .filter(|(path, code)| code.plan != Plan::Kept && !own_files.contains(path))
        .map(|(path, _)| path.clone())
        .collect();
    // Why the map leaves out each file (33a, D750).
    let mut left: Vec<(String, LeftOutReason)> = run
        .plan
        .iter()
        .filter_map(|(path, code)| match code.plan {
            Plan::Left(_) if own_files.contains(path) => None,
            Plan::Left(reason) => Some((path.clone(), reason)),
            Plan::Kept | Plan::Outside => None,
        })
        .collect();
    for path in repo
        .iter()
        .filter(|path| !is_rb(path) && !run.plan.contains_key(*path))
    {
        if let Some(at) = run.apps.owner(path)
            && !request::is_template(run, at, path)
            && let Some(reason) = by_folder(&folders_below(&run.apps.list[at].folder, path))
        {
            not_owned.push(path.clone());
            left.push((path.clone(), reason));
        }
    }
    let app_names = run
        .apps
        .list
        .iter()
        .map(|app| name(&RUBY_APP, &app.folder))
        .collect::<Result<Vec<_>, _>>()?;
    let services = crate::services::services(repo, run, files, &parts, &own, &app_names)?;
    list.extend(services.entries);
    // The jobs of the declared schedules (27e, D418).
    let jobs = crate::jobs::jobs(repo, run, files, &own, &kept)?;
    list.extend(jobs.entries);
    parts.extend(jobs.parts);
    all.extend(jobs.uses);
    let mut tables = Vec::new();
    for (at, app) in run.apps.list.iter().enumerate() {
        if is_rails(run.words[at].word) {
            let found =
                crate::tables::tables(repo, &app.folder, &by_app[at], &own[at], &rules[at], files)?;
            tables.extend(found);
        }
    }
    let mut facts = Facts {
        tables,
        parts,
        uses: all,
        not_owned,
        left,
        not_looked_for: list,
        packages: services.packages,
        variables: services.variables,
        local_calls: services.local_calls,
        addresses: services.addresses,
        hosts,
        folder_words,
        reads,
        shown: of_request.shown,
        ..Facts::default()
    };
    facts.sort();
    facts.check_unique_names()?;
    Ok(facts)
}
