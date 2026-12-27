//! One run of the reader before its facts: the Apps, the parse of their
//! code files, the imports between the files and the files that each App
//! keeps. A package with nothing left is no App (19a), and the run is
//! made again without it; each file is parsed one time.

use std::collections::{BTreeMap, HashMap, HashSet};

use ikarita_model::ReaderError;

use crate::apps::{self, Apps, Owner, Source};
use crate::child::{JsFiles, Read};
use crate::entry::{Entries, entry_files};
use crate::keep::{self, Code, Status, needs_parse};
use crate::paths::{file_name, is_component};
use crate::resolve::{Resolver, Target};
use crate::scan::Repo;
use crate::tsconfig::Configs;

/// The state of a run after its last round.
pub(crate) struct Run {
    pub apps: Apps,
    pub plan: BTreeMap<String, Code>,
    pub reads: HashMap<String, Read>,
    pub status: Status,
    pub entries: Vec<Entries>,
    /// The targets of the imports of each parsed file, with their lines.
    pub resolved: HashMap<String, Vec<(Target, u32)>>,
    /// The folders of the packages with nothing left: their files are no
    /// loose files.
    pub dropped: Vec<String>,
}

/// The run of the reader on a repository.
///
/// # Errors
///
/// `ReadFailed` when a file cannot be read; `Internal` when a parse child
/// fails.
pub(crate) fn run<'r>(
    repo: &'r Repo<'r>,
    configs: &mut Configs<'r, '_>,
    files: &mut JsFiles,
) -> Result<Run, ReaderError> {
    let mut apps = apps::find(repo);
    let mut reads: HashMap<String, Read> = HashMap::new();
    let mut dropped: Vec<String> = Vec::new();
    loop {
        let plan = keep::plan(repo, &apps);
        let new: Vec<&String> = plan
            .iter()
            .filter(|(path, code)| needs_parse(code) && !reads.contains_key(*path))
            .map(|(path, _)| path)
            .collect();
        let parsed = files.read_all(&new)?;
        reads.extend(new.into_iter().cloned().zip(parsed));
        let left = |path: &str| {
            plan.get(path).is_some_and(|code| code.reason.is_some())
                || matches!(reads.get(path), Some(Read::Minified))
        };
        let mut resolver = Resolver::new(repo, &apps, configs, &left);
        let entries: Vec<Entries> = (0..apps.list.len())
            .map(|at| entry_files(&mut resolver, at))
            .collect();
        let mut resolved: HashMap<String, Vec<(Target, u32)>> = HashMap::new();
        let mut edges: HashMap<String, Vec<String>> = HashMap::new();
        for path in plan.keys() {
            let Some(Read::File { file, .. }) = reads.get(path) else {
                continue;
            };
            let mut targets = Vec::with_capacity(file.imports.len());
            for import in &file.imports {
                let target = resolver.resolve(path, &import.name);
                if let Target::File(to) = &target {
                    edges.entry(path.clone()).or_default().push(to.clone());
                }
                targets.push((target, import.line));
            }
            resolved.insert(path.clone(), targets);
        }
        let all: HashSet<String> = entries.iter().flat_map(|e| e.all.iter().cloned()).collect();
        let status = keep::status(&plan, &reads, &edges, &all);
        let empty: HashSet<usize> = (0..apps.list.len())
            .filter(|at| {
                apps.list[*at].source == Source::Package
                    && !has_left(repo, &apps, &plan, &status, *at)
            })
            .collect();
        if empty.is_empty() {
            return Ok(Run {
                apps,
                plan,
                reads,
                status,
                entries,
                resolved,
                dropped,
            });
        }
        dropped.extend(empty.iter().map(|at| apps.list[*at].folder.clone()));
        let list = apps
            .list
            .iter()
            .enumerate()
            .filter(|(at, _)| !empty.contains(at))
            .map(|(_, app)| app.clone())
            .collect();
        apps = Apps::of(list);
    }
}

/// True when something is left in the App: a kept code file, a component
/// file or an `index.html` (19a, "Step 1").
fn has_left(
    repo: &Repo<'_>,
    apps: &Apps,
    plan: &BTreeMap<String, Code>,
    status: &Status,
    at: usize,
) -> bool {
    let kept = plan
        .iter()
        .any(|(path, code)| code.app == Some(at) && status.kept.contains(path));
    kept || repo.files.iter().any(|path| {
        (is_component(path) || file_name(path) == "index.html")
            && apps.owner(repo, path) == Owner::App(at)
    })
}
