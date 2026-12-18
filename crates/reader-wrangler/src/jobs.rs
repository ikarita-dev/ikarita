//! The jobs of a Wrangler file (21c): one cron trigger for each file with
//! a cron, one queue consumer for each file with a consumer, their facts,
//! the relation `consumes` to each queue, and the code that each job runs
//! as a `RunsFact` for the core.

use std::collections::BTreeMap;

use ikarita_model::{
    Fact, FactKind, FactName, Folder, PartFact, PartKind, Place, Qualifier, ReaderError, RunsFact,
    StableName, UsesFact, UsesTarget,
};

use crate::entry::{Entry, Role};
use crate::fields::Crons;
use crate::files::folder_of;
use crate::kinds::{CRON_TRIGGER, QUEUE_CONSUMER};

/// What the jobs need of one Wrangler file.
pub(crate) struct JobFile<'a> {
    pub path: &'a str,
    /// The top-level `name`.
    pub name: Option<&'a str>,
    pub crons: &'a [Crons],
    pub environments: &'a [String],
    /// The `main` of each scope, from the root (`served::mains`).
    pub mains: Vec<(Option<String>, String)>,
}

/// The jobs and their facts.
#[derive(Default)]
pub(crate) struct Jobs {
    pub parts: Vec<PartFact>,
    pub uses: Vec<UsesFact>,
    pub runs: Vec<RunsFact>,
}

/// One job before its stable name: its kind, file, place, facts, the
/// scope of the code that it runs, and its queues.
struct Job<'a> {
    kind: &'static PartKind,
    file: usize,
    line: u32,
    facts: Vec<Fact>,
    scope: Option<Option<String>>,
    handler: &'static str,
    /// The consumer entries, with the stable name of their queue.
    queues: Vec<(&'a Entry, &'a StableName)>,
}

/// The jobs of the files. `queue_of` gives the stable name of the data
/// store of each consumer entry, by its index in `entries`.
///
/// # Errors
///
/// `Internal` for a folder that is not in the form of the model.
pub(crate) fn jobs<'a>(
    files: &[JobFile<'_>],
    entries: &'a [Entry],
    queue_of: &dyn Fn(usize) -> Option<&'a StableName>,
) -> Result<Jobs, ReaderError> {
    let mut list = Vec::new();
    for (index, file) in files.iter().enumerate() {
        list.extend(cron_trigger(index, file));
        let consumers: Vec<(&Entry, &StableName)> = entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.file == index && entry.role == Role::Consumer)
            .filter_map(|(at, entry)| Some((entry, queue_of(at)?)))
            .collect();
        list.extend(queue_consumer(index, file, consumers));
    }
    let mut counts: BTreeMap<(&str, String), usize> = BTreeMap::new();
    for job in &list {
        *counts
            .entry((job.kind.value, label(&files[job.file])))
            .or_default() += 1;
    }
    let mut jobs = Jobs::default();
    for job in list {
        let file = &files[job.file];
        let label = label(file);
        let mut name = format!("{}:{label}", job.kind.value);
        if counts.get(&(job.kind.value, label.clone())) > Some(&1) {
            let folder =
                Folder::new(folder_of(file.path)).map_err(|error| ReaderError::Internal {
                    message: format!("the folder of {}: {error}", file.path),
                })?;
            name.push_str(&format!("@{}", Qualifier::Folder(folder)));
        }
        let name = StableName::from_text(&name);
        let place = Place::line(file.path, job.line);
        for (entry, queue) in &job.queues {
            jobs.uses.push(UsesFact {
                from: name.clone(),
                target: UsesTarget::Part((*queue).clone()),
                fact: FactKind::Consumes,
                name: entry.resource.clone(),
                place: Place::line(file.path, entry.line),
            });
        }
        let main = job.scope.and_then(|scope| {
            file.mains
                .iter()
                .find(|(of, _)| *of == scope)
                .map(|(_, main)| main.clone())
        });
        if let Some(main) = main {
            jobs.runs.push(RunsFact {
                job: name.clone(),
                main,
                handler: job.handler.to_owned(),
                place: place.clone(),
            });
        }
        let mut part = PartFact::new(name, job.kind, &label, place);
        part.facts = job.facts;
        part.sort();
        jobs.parts.push(part);
    }
    Ok(jobs)
}

/// The label of a job: the top-level `name` of its file, else the folder
/// of the file.
fn label(file: &JobFile<'_>) -> String {
    file.name
        .map_or_else(|| folder_of(file.path).to_owned(), str::to_owned)
}

fn fact(name: FactName, value: String) -> Fact {
    Fact { name, value }
}

/// The facts `worker` and `wrangler-file` of a job of the file.
fn file_facts(file: &JobFile<'_>, facts: &mut Vec<Fact>) {
    if let Some(name) = file.name {
        facts.push(fact(FactName::Worker, name.to_owned()));
    }
    facts.push(fact(FactName::WranglerFile, file.path.to_owned()));
}

/// The cron trigger of a file with at least one cron in a scope.
fn cron_trigger<'a>(index: usize, file: &JobFile<'_>) -> Option<Job<'a>> {
    let first = file.crons.first()?;
    let top: &[String] = file
        .crons
        .iter()
        .find(|crons| crons.scope.is_none())
        .map_or(&[], |crons| &crons.list);
    let mut facts: Vec<Fact> = top
        .iter()
        .map(|cron| fact(FactName::Schedule, cron.clone()))
        .collect();
    // The scopes with a cron, the top level first: the code of the job is
    // the `main` of the first one.
    let mut running = (!top.is_empty()).then_some(None);
    for environment in file.environments {
        let own = file
            .crons
            .iter()
            .find(|crons| crons.scope.as_deref() == Some(environment.as_str()));
        let crons = match own {
            Some(own) if own.list.is_empty() => {
                facts.push(fact(FactName::Environment, format!("{environment}: none")));
                continue;
            }
            Some(own) => {
                for cron in &own.list {
                    facts.push(fact(
                        FactName::Environment,
                        format!("{environment}: {cron}"),
                    ));
                }
                &own.list
            }
            None if !top.is_empty() => {
                facts.push(fact(FactName::Environment, environment.clone()));
                top
            }
            None => continue,
        };
        if !crons.is_empty() {
            running.get_or_insert(Some(environment.clone()));
        }
    }
    running.as_ref()?;
    file_facts(file, &mut facts);
    Some(Job {
        kind: &CRON_TRIGGER,
        file: index,
        line: first.line,
        facts,
        scope: running,
        handler: "scheduled",
        queues: Vec::new(),
    })
}

/// The queue consumer of a file with at least one consumer.
fn queue_consumer<'a>(
    index: usize,
    file: &JobFile<'_>,
    consumers: Vec<(&'a Entry, &'a StableName)>,
) -> Option<Job<'a>> {
    let (first, _) = consumers.first()?;
    let mut facts = Vec::new();
    for (entry, _) in &consumers {
        let queue = entry.resource.clone().unwrap_or_default();
        facts.push(match &entry.scope {
            None => fact(FactName::Queue, queue),
            Some(environment) => fact(FactName::Environment, format!("{environment}: {queue}")),
        });
    }
    file_facts(file, &mut facts);
    Some(Job {
        kind: &QUEUE_CONSUMER,
        file: index,
        line: first.line,
        scope: Some(first.scope.clone()),
        facts,
        handler: "queue",
        queues: consumers,
    })
}

#[cfg(test)]
mod tests;
