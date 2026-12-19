//! The facts of a run (27a to 27c): the parts, the relations of the
//! `require` lines, of the constants and of the gems of the repository,
//! the files that are not owned, and what the map did not look for.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{FactKind, Facts, NotLookedFor, Place, ReaderError, UsesFact, UsesTarget};

use crate::child::RbFiles;
use crate::entries::{self, ANCESTORS, IN_CODE, NOT_HELD, OVER_FILES, UNREADABLE, entry};
use crate::index::{Index, roots};
use crate::keep::{Plan, by_folder};
use crate::kinds::{RUBY_APP, RUBY_FILE};
use crate::parts::{name, parts};
use crate::paths::{folders_below, is_rb};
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
    let mut constants = Lowest::new();
    let mut imports = Lowest::new();
    for (at, mine) in by_app.iter().enumerate() {
        let mut index = own[at].clone();
        for dep in &run.deps[at] {
            index.extend(&own[dep.to]);
        }
        for path in mine {
            list.extend(entries::of_file(path, files.reply(path)));
            let Some(file) = files.code(path) else {
                continue;
            };
            for reference in &file.references {
                let nesting = &file.nestings[reference.nesting as usize];
                if let Some(to) = index.resolve(&reference.name, nesting)
                    && kept.contains(to)
                {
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
    let parts = parts(repo, run, &by_app, &roots, files)?;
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
    for path in repo
        .iter()
        .filter(|path| !is_rb(path) && !run.plan.contains_key(*path))
    {
        if let Some(at) = run.apps.owner(path)
            && by_folder(&folders_below(&run.apps.list[at].folder, path)).is_some()
        {
            not_owned.push(path.clone());
        }
    }
    let mut facts = Facts {
        parts,
        uses: all,
        not_owned,
        not_looked_for: list,
        ..Facts::default()
    };
    facts.sort();
    facts.check_unique_names()?;
    Ok(facts)
}
