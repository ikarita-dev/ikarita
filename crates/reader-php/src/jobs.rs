use std::collections::{BTreeMap, HashMap};

use ikarita_model::{
    Fact, FactKind, FactName, Folder, NotLookedFor, PartFact, PartKind, Place, Qualifier,
    ReaderError, StableName, UsesFact, UsesTarget,
};

use crate::classes::Classes;
use crate::entries::{IN_CODE_JOBS, NO_CODE, entry};
use crate::kinds::{PHP_APP, PHP_FILE, SYMFONY_SCHEDULE};
use crate::parse::{HOLE, PhpFile, argument};
use crate::parts::name;
use crate::request::Folders;
use crate::run::Run;

pub(crate) mod laravel;

/// What a job runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum What {
    /// The full name of a class.
    Class(String),
    /// A command with its arguments, or a program.
    Command(String),
    /// Code of the schedule file.
    Code,
}

/// One schedule that the code declares (31f, D580).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Task {
    pub kind: &'static PartKind,
    pub label: String,
    pub what: What,
    /// The time as the code writes it.
    pub schedule: Option<String>,
    pub environments: Vec<String>,
    pub place: Place,
}

/// What the reader gives for the jobs.
#[derive(Default)]
pub(crate) struct Jobs {
    pub parts: Vec<PartFact>,
    pub uses: Vec<UsesFact>,
    pub entries: Vec<NotLookedFor>,
}

const CRON: &str = "Symfony\\Component\\Scheduler\\Attribute\\AsCronTask";
const PERIODIC: &str = "Symfony\\Component\\Scheduler\\Attribute\\AsPeriodicTask";
const SCHEDULE: &str = "Symfony\\Component\\Scheduler\\Attribute\\AsSchedule";

fn short(class: &str) -> String {
    class.rsplit('\\').next().unwrap_or(class).to_owned()
}

/// The schedules of one kept file of Symfony: the attributes of its classes,
/// and the messages of a class with `#[AsSchedule]`. `command` is the name
/// of the command of a class.
pub(crate) fn of_file(
    path: &str,
    file: &PhpFile,
    command: impl Fn(&str) -> Option<String>,
) -> (Vec<Task>, Vec<NotLookedFor>) {
    let mut tasks = Vec::new();
    let mut entries = Vec::new();
    let in_code = |line| entry(IN_CODE_JOBS, Some(Place::line(path, line)));
    for decl in &file.decls {
        for attribute in &decl.attributes {
            let key = match attribute.name.as_str() {
                CRON => "expression",
                PERIODIC => "frequency",
                _ => continue,
            };
            let time = argument(&attribute.args, 0, key).and_then(|value| value.text());
            let Some(time) = time else {
                entries.push(in_code(attribute.line));
                continue;
            };
            let label = match &attribute.method {
                Some(method) => format!("{}::{method}", short(&decl.name)),
                None => command(&decl.name).unwrap_or_else(|| short(&decl.name)),
            };
            tasks.push(Task {
                kind: &SYMFONY_SCHEDULE,
                label,
                what: What::Class(decl.name.clone()),
                schedule: Some(time.to_owned()),
                environments: Vec::new(),
                place: Place::line(path, attribute.line),
            });
        }
    }
    let declares = file
        .decls
        .iter()
        .flat_map(|decl| &decl.attributes)
        .any(|attribute| attribute.name == SCHEDULE);
    for message in file.recurring.iter().filter(|_| declares) {
        match (&message.class, message.time.contains(HOLE)) {
            (Some(class), false) => tasks.push(Task {
                kind: &SYMFONY_SCHEDULE,
                label: short(class),
                what: What::Class(class.clone()),
                schedule: Some(message.time.clone()),
                environments: Vec::new(),
                place: Place::line(path, message.line),
            }),
            _ => entries.push(in_code(message.line)),
        }
    }
    (tasks, entries)
}

fn fact(name: FactName, value: &str) -> Fact {
    Fact {
        name,
        value: value.to_owned(),
    }
}

/// The jobs of the schedules of each App. The schedules with one label are
/// one job. `commands` gives the part of each command of each App.
///
/// # Errors
///
/// `Internal` for a stable name that is not in the form of the model.
pub(crate) fn build(
    run: &Run,
    classes: &Classes<'_>,
    commands: &HashMap<(usize, String), StableName>,
    folders: &[Folders],
    tasks: Vec<(usize, Task)>,
) -> Result<Jobs, ReaderError> {
    let mut by_job: BTreeMap<(&str, String, usize), Vec<Task>> = BTreeMap::new();
    for (at, task) in tasks {
        by_job
            .entry((task.kind.value, task.label.clone(), at))
            .or_default()
            .push(task);
    }
    let mut labels: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for (kind, label, _) in by_job.keys() {
        *labels.entry((kind, label)).or_default() += 1;
    }
    let mut out = Jobs::default();
    for ((kind, label, at), tasks) in &by_job {
        let folder = &run.apps.list[*at].folder;
        let mut text = format!("{kind}:{label}");
        if labels[&(*kind, label.as_str())] > 1 {
            let folder = Folder::new(folder).map_err(|error| ReaderError::Internal {
                message: error.to_string(),
            })?;
            text.push_str(&format!("@{}", Qualifier::Folder(folder)));
        }
        let job = StableName::from_text(&text);
        let Some(first) = tasks.iter().min_by(|a, b| a.place.cmp(&b.place)) else {
            continue;
        };
        let mut part = PartFact::new(job.clone(), first.kind, label, first.place.clone());
        let mut targets: BTreeMap<StableName, (Place, String)> = BTreeMap::new();
        for task in tasks {
            let facts = &mut part.facts;
            facts.extend(
                task.schedule
                    .iter()
                    .map(|time| fact(FactName::LocalSchedule, time)),
            );
            facts.extend(
                task.environments
                    .iter()
                    .map(|name| fact(FactName::Environment, name)),
            );
            facts.push(fact(FactName::ScheduleFile, &task.place.path));
            // The code of a closure is in the file of the schedule.
            let app = || -> Result<StableName, ReaderError> {
                let app = name(&PHP_APP, folder)?;
                Ok(folders[*at].holder(&task.place.path, &app))
            };
            let (target, found) = match &task.what {
                What::Class(class) => {
                    facts.push(fact(FactName::Class, class));
                    let Some(path) = classes.file(*at, class) else {
                        out.entries.push(entry(NO_CODE, Some(task.place.clone())));
                        continue;
                    };
                    (name(&PHP_FILE, &path)?, class.clone())
                }
                What::Command(command) => {
                    facts.push(fact(FactName::Command, command));
                    let word = command.split_whitespace().next().unwrap_or(command);
                    let own = commands.get(&(*at, word.to_owned())).cloned();
                    (own.map_or_else(app, Ok)?, command.clone())
                }
                What::Code => (app()?, label.clone()),
            };
            let item = targets
                .entry(target)
                .or_insert_with(|| (task.place.clone(), found.clone()));
            if task.place < item.0 {
                *item = (task.place.clone(), found);
            }
        }
        out.uses.extend(
            targets
                .into_iter()
                .map(|(target, (place, found))| UsesFact {
                    from: job.clone(),
                    target: UsesTarget::Part(target),
                    fact: FactKind::Runs,
                    name: Some(found),
                    place,
                }),
        );
        part.facts.sort();
        part.facts.dedup();
        part.sort();
        out.parts.push(part);
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
