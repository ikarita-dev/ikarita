use std::collections::{BTreeMap, HashMap};

use ikarita_model::{
    Fact, FactKind, FactName, Folder, NotLookedFor, PartFact, PartKind, Place, Qualifier,
    ReaderError, StableName, UsesFact, UsesTarget,
};

use crate::entries::{IN_CODE_JOBS, NO_CODE, entry};
use crate::kinds::{AIRFLOW_DAG, APSCHEDULER_JOB, CELERY_BEAT};
use crate::look::Look;
use crate::parse::{Expr, Planned, Timer};
use crate::parts::Parts;
use crate::resolve::Spot;

/// What the reader gives for the jobs (32g, D635).
#[derive(Default)]
pub(crate) struct Jobs {
    pub parts: Vec<PartFact>,
    pub uses: Vec<UsesFact>,
    pub entries: Vec<NotLookedFor>,
}

/// One schedule with a fixed time.
struct Task {
    kind: &'static PartKind,
    time: String,
    /// The name of the task, and the file of its code when the map has it.
    command: Option<String>,
    code: Option<String>,
    place: Place,
}

/// The tasks of Celery with a name of their own: `@shared_task(name="x")`.
type Named = HashMap<String, String>;

fn named(look: &Look<'_>, kept: &[Vec<&str>]) -> Named {
    let mut found = Named::new();
    for path in kept.iter().flatten() {
        let acts = look.file(path).map_or(&[][..], |file| &file.web.acts);
        for act in acts {
            let call = &act.call;
            if matches!(call.last(), "task" | "shared_task")
                && let Some(name) = call.of(&["name"])
            {
                let name = look.text(path, name, call.line);
                found.entry(name).or_insert_with(|| (*path).to_owned());
            }
        }
    }
    found
}

fn last(name: &str) -> String {
    name.rsplit(['.', ':']).next().unwrap_or(name).to_owned()
}

/// The name of a task and the file of its code.
fn code(
    look: &Look<'_>,
    named: &Named,
    path: &str,
    task: &Expr,
) -> (Option<String>, Option<String>) {
    match task {
        Expr::Text(name) => {
            let found = named.get(name).cloned().or_else(|| {
                let spot = look.absolute(path, &name.replace(':', "."))?;
                matches!(spot, Spot { name: Some(_), .. }).then_some(spot.path)
            });
            (Some(name.clone()), found)
        }
        Expr::Name(name) => {
            // `close.name` is the text of the name of the task.
            let name = name.strip_suffix(".name").unwrap_or(name);
            let found = look.code(path, name).map(|place| place.path);
            // A function inside another one, and a method, are in the file
            // itself.
            let here = !name.contains('.') || name.starts_with("self.");
            let own = || here.then(|| path.to_owned());
            (Some(last(name)), found.or_else(own))
        }
        // `close.s()`, `close.signature(…)`.
        Expr::Call(call) => {
            let signs = matches!(call.last(), "s" | "si" | "signature");
            let name = if signs { call.object() } else { &call.name };
            code(look, named, path, &Expr::Name(name.to_owned()))
        }
        _ => (None, None),
    }
}

fn fact(name: FactName, value: &str) -> Fact {
    Fact {
        name,
        value: value.to_owned(),
    }
}

/// The label of a schedule: the name that the code gives, else the name of
/// the function.
fn label(planned: &Planned, command: Option<&str>) -> Option<String> {
    let label = planned.label.clone();
    label
        .or_else(|| command.map(last))
        .filter(|l| !l.is_empty())
}

/// The jobs of the schedules of each App. The schedules with one label are
/// one job (D657).
///
/// # Errors
///
/// `Internal` for a folder that is not in the form of the model.
pub(crate) fn jobs(
    look: &Look<'_>,
    kept: &[Vec<&str>],
    parts: &Parts,
) -> Result<Jobs, ReaderError> {
    let mut out = Jobs::default();
    let mut by_job: BTreeMap<(&str, String, usize), Vec<Task>> = BTreeMap::new();
    let mut names: Option<Named> = None;
    for (at, mine) in kept.iter().enumerate() {
        for path in mine {
            let list = look.file(path).map_or(&[][..], |file| &file.jobs);
            for planned in list {
                let place = Place::line(path, planned.line);
                let names = names.get_or_insert_with(|| named(look, kept));
                let (command, file) = code(look, names, path, &planned.task);
                let label = label(planned, command.as_deref());
                let (Some(time), Some(label)) = (&planned.time, label) else {
                    out.entries.push(entry(IN_CODE_JOBS, Some(place)));
                    continue;
                };
                let kind = match planned.timer {
                    Timer::Celery => &CELERY_BEAT,
                    Timer::Scheduler => &APSCHEDULER_JOB,
                    Timer::Airflow => &AIRFLOW_DAG,
                };
                let own = planned.timer == Timer::Airflow;
                by_job
                    .entry((kind.value, label, at))
                    .or_default()
                    .push(Task {
                        kind,
                        time: time.clone(),
                        command,
                        code: if own { Some((*path).to_owned()) } else { file },
                        place,
                    });
            }
        }
    }
    let mut labels: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for (kind, label, _) in by_job.keys() {
        *labels.entry((kind, label)).or_default() += 1;
    }
    for ((kind, label, at), tasks) in &by_job {
        let mut text = format!("{kind}:{label}");
        if labels[&(*kind, label.as_str())] > 1 {
            let folder = &look.run.apps.list[*at].folder;
            let folder = Folder::new(folder).map_err(|error| ReaderError::Internal {
                message: error.to_string(),
            })?;
            text.push_str(&format!("@{}", Qualifier::Folder(folder)));
        }
        let job = StableName::from_text(&text);
        out.job(&job, label, tasks, parts);
    }
    Ok(out)
}

impl Jobs {
    fn job(&mut self, job: &StableName, label: &str, tasks: &[Task], parts: &Parts) {
        let Some(first) = tasks.iter().min_by(|a, b| a.place.cmp(&b.place)) else {
            return;
        };
        let mut part = PartFact::new(job.clone(), first.kind, label, first.place.clone());
        let mut targets: BTreeMap<&StableName, (Place, String)> = BTreeMap::new();
        for task in tasks {
            part.facts.push(fact(FactName::LocalSchedule, &task.time));
            part.facts
                .push(fact(FactName::ScheduleFile, &task.place.path));
            if let Some(command) = &task.command {
                part.facts.push(fact(FactName::Command, command));
            }
            let code = task.code.as_ref().and_then(|path| parts.of_file.get(path));
            let Some(target) = code else {
                self.entries.push(entry(NO_CODE, Some(task.place.clone())));
                continue;
            };
            let name = task.command.clone().unwrap_or_else(|| label.to_owned());
            let item = targets
                .entry(target)
                .or_insert_with(|| (task.place.clone(), name.clone()));
            if task.place < item.0 {
                *item = (task.place.clone(), name);
            }
        }
        self.uses
            .extend(targets.into_iter().map(|(target, (place, name))| UsesFact {
                from: job.clone(),
                target: UsesTarget::Part(target.clone()),
                fact: FactKind::Runs,
                name: Some(name),
                place,
            }));
        part.sort();
        self.parts.push(part);
    }
}

#[cfg(test)]
mod tests;
