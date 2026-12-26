//! The jobs of the declared schedules (27e, "Jobs from declared
//! schedules"; D206, D418): the tasks of `config/recurring.yml` of Solid
//! Queue, the keys of the schedule of sidekiq-cron and sidekiq-scheduler,
//! and the `every` blocks of `config/schedule.rb` of whenever. A job runs
//! the file of its class (exact), or the App for a command (21c).

use std::collections::{BTreeMap, BTreeSet};

use ikarita_jsonc::yaml::{self, Entry, Value};
use ikarita_model::{
    Fact, FactKind, FactName, Folder, NotLookedFor, PartFact, PartKind, Place, Qualifier,
    ReaderError, StableName, UsesFact, UsesTarget,
};

use crate::child::{Kind, RbFiles, Read};
use crate::entries::{IN_CODE_JOBS, NO_CODE, UNREADABLE_JOBS, entry};
use crate::index::Index;
use crate::kinds::{RECURRING_TASK, RUBY_APP, RUBY_FILE, SIDEKIQ_CRON, WHENEVER_JOB};
use crate::parts::name;
use crate::paths::in_folder;
use crate::run::Run;
use crate::word::{is_rails, names};

/// The keys of a task of Solid Queue.
const SOLID_QUEUE: [&str; 3] = ["class", "command", "schedule"];
/// The keys of a job of sidekiq-cron and sidekiq-scheduler; the first one
/// that a job has is its schedule.
const SIDEKIQ: [&str; 5] = ["cron", "every", "at", "in", "interval"];

/// One declaration of a job in one file, before the jobs of one key are
/// joined.
#[derive(Clone, Debug, Default)]
struct Task {
    file: String,
    line: u32,
    environment: Option<String>,
    schedule: Option<String>,
    class: Option<String>,
    commands: Vec<String>,
}

/// What the reader gives for the jobs.
#[derive(Default)]
pub(crate) struct Jobs {
    pub parts: Vec<PartFact>,
    pub uses: Vec<UsesFact>,
    pub entries: Vec<NotLookedFor>,
    /// The schedule files that cannot be read.
    pub unread: Vec<String>,
}

impl Jobs {
    fn cannot_read(&mut self, path: &str) {
        self.entries
            .push(entry(UNREADABLE_JOBS, Some(Place::file(path))));
        self.unread.push(path.to_owned());
    }
}

/// The tasks of a mapping: each key whose mapping holds a key of `known`
/// is a task; else, a key whose value is a mapping is an environment of
/// tasks (Solid Queue writes `production:`).
fn tasks(top: &[Entry], file: &str, known: &[&str], list: &mut Vec<(String, Task)>) {
    let is_task = |map: &[Entry]| map.iter().any(|e| known.contains(&e.name()));
    for item in top {
        let Value::Map(map) = &item.value else {
            continue;
        };
        if is_task(map) {
            list.push((item.key.clone(), task(map, file, item.line, None, known)));
            continue;
        }
        for inner in map {
            if let Value::Map(fields) = &inner.value
                && is_task(fields)
            {
                let env = Some(item.key.clone());
                list.push((
                    inner.key.clone(),
                    task(fields, file, inner.line, env, known),
                ));
            }
        }
    }
}

fn task(map: &[Entry], file: &str, line: u32, env: Option<String>, known: &[&str]) -> Task {
    let schedule = if known == SOLID_QUEUE {
        yaml::text(map, "schedule")
    } else {
        SIDEKIQ.iter().find_map(|key| yaml::text(map, key))
    };
    Task {
        file: file.to_owned(),
        line,
        environment: env,
        schedule: schedule.map(str::to_owned),
        class: yaml::text(map, "class").map(str::to_owned),
        commands: yaml::text(map, "command")
            .map(str::to_owned)
            .into_iter()
            .collect(),
    }
}

/// The schedule files of YAML of one App, with their kind.
fn yaml_tasks(
    repo: &[String],
    files: &mut RbFiles,
    folder: &str,
    sources: &[(&str, &PartKind)],
    out: &mut Jobs,
) -> Result<Vec<(&'static PartKind, String, Task)>, ReaderError> {
    let mut found = Vec::new();
    for (file, kind) in sources {
        let path = in_folder(folder, file);
        if repo.binary_search(&path).is_err() {
            continue;
        }
        let Read::Yaml(read) = files.read(&path, Kind::Yaml)? else {
            out.cannot_read(&path);
            continue;
        };
        let Some(top) = read else {
            out.cannot_read(&path);
            continue;
        };
        let mut list = Vec::new();
        if kind.value == RECURRING_TASK.value {
            tasks(top, &path, &SOLID_QUEUE, &mut list);
        } else if file.ends_with("sidekiq.yml") {
            // sidekiq-scheduler: `:scheduler:` / `:schedule:`, or an old
            // `:schedule:` at the top.
            let schedule = yaml::map(top, "scheduler")
                .and_then(|scheduler| yaml::map(scheduler, "schedule"))
                .or_else(|| yaml::map(top, "schedule"));
            if let Some(schedule) = schedule {
                tasks(schedule, &path, &SIDEKIQ, &mut list);
            }
        } else {
            tasks(top, &path, &SIDEKIQ, &mut list);
        }
        let kind: &'static PartKind = if kind.value == RECURRING_TASK.value {
            &RECURRING_TASK
        } else {
            &SIDEKIQ_CRON
        };
        for (key, mut task) in list {
            // sidekiq-scheduler takes the name of a job as its class when
            // it has none (D471).
            if kind.value == SIDEKIQ_CRON.value
                && task.class.is_none()
                && key.starts_with(|c: char| c.is_ascii_uppercase())
            {
                task.class = Some(key.clone());
            }
            found.push((kind, key, task));
        }
    }
    Ok(found)
}

/// The `every` blocks of `config/schedule.rb` of whenever.
fn whenever_tasks(
    files: &mut RbFiles,
    path: &str,
    out: &mut Jobs,
) -> Result<Vec<(&'static PartKind, String, Task)>, ReaderError> {
    let Read::Dsl(file) = files.read(path, Kind::Dsl)? else {
        out.cannot_read(path);
        return Ok(Vec::new());
    };
    let mut found = Vec::new();
    for (at, call) in file.calls.iter().enumerate() {
        if call.method != "every" || call.receiver.is_some() || !call.block {
            continue;
        }
        let Some(time) = &call.written else {
            out.entries
                .push(entry(IN_CODE_JOBS, Some(Place::line(path, call.line))));
            continue;
        };
        let commands = file
            .calls
            .iter()
            .filter(|inner| inner.parent == u32::try_from(at).ok())
            .filter_map(|inner| match inner.args.first() {
                Some(crate::parse::Arg::Str(value)) => {
                    Some(format!("{} \"{value}\"", inner.method))
                }
                _ => None,
            })
            .collect();
        let task = Task {
            file: path.to_owned(),
            line: call.line,
            schedule: Some(time.clone()),
            commands,
            ..Task::default()
        };
        found.push((&WHENEVER_JOB, time.clone(), task));
    }
    Ok(found)
}

/// The jobs of a run. `own` is the index of each App; `kept` the kept
/// code files.
///
/// # Errors
///
/// An error of the read of a file; `Internal` for a stable name that is
/// not in the form of the model.
pub(crate) fn jobs(
    repo: &[String],
    run: &Run,
    files: &mut RbFiles,
    own: &[Index],
    kept: &BTreeSet<&str>,
) -> Result<Jobs, ReaderError> {
    let mut out = Jobs::default();
    // The tasks of each App, by kind and key.
    let mut by_job: BTreeMap<(&'static str, String, usize), (&'static PartKind, Vec<Task>)> =
        BTreeMap::new();
    for (at, app) in run.apps.list.iter().enumerate() {
        let gems = names(&run.apps, at, true);
        let mut sources: Vec<(&str, &PartKind)> = Vec::new();
        if is_rails(run.words[at].word) {
            sources.push(("config/recurring.yml", &RECURRING_TASK));
        }
        if gems.contains("sidekiq-cron") || gems.contains("sidekiq-scheduler") {
            sources.push(("config/schedule.yml", &SIDEKIQ_CRON));
            sources.push(("config/sidekiq.yml", &SIDEKIQ_CRON));
        }
        let mut found = yaml_tasks(repo, files, &app.folder, &sources, &mut out)?;
        let schedule = in_folder(&app.folder, "config/schedule.rb");
        if gems.contains("whenever") && repo.binary_search(&schedule).is_ok() {
            found.extend(whenever_tasks(files, &schedule, &mut out)?);
        }
        if let Some(gem) = run
            .apps
            .gemfile(at)
            .and_then(|gemfile| gemfile.gems.iter().find(|gem| gem.name == "good_job"))
            && let Some(path) = &app.gemfile
        {
            out.entries
                .push(entry(IN_CODE_JOBS, Some(Place::line(path, gem.line))));
        }
        for (kind, key, task) in found {
            by_job
                .entry((kind.value, key, at))
                .or_insert_with(|| (kind, Vec::new()))
                .1
                .push(task);
        }
    }
    let mut labels: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for (kind, label, _) in by_job.keys() {
        *labels.entry((kind, label)).or_default() += 1;
    }
    for ((kind_value, label, at), (kind, tasks)) in &by_job {
        let folder = &run.apps.list[*at].folder;
        let mut text = format!("{kind_value}:{label}");
        if labels[&(*kind_value, label.as_str())] > 1 {
            let folder = Folder::new(folder).map_err(|error| ReaderError::Internal {
                message: error.to_string(),
            })?;
            text.push_str(&format!("@{}", Qualifier::Folder(folder)));
        }
        let job = StableName::from_text(&text);
        let first = tasks
            .iter()
            .min_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)))
            .map_or_else(|| Place::file(folder), |t| Place::line(&t.file, t.line));
        let mut part = PartFact::new(job.clone(), kind, label, first.clone());
        let fact = |name, value: &str| Fact {
            name,
            value: value.to_owned(),
        };
        let mut targets: BTreeMap<StableName, (Place, String)> = BTreeMap::new();
        let mut missing: Option<Place> = None;
        let mut index = own[*at].clone();
        for dep in &run.deps[*at] {
            index.extend(&own[dep.to]);
        }
        for task in tasks {
            let place = Place::line(&task.file, task.line);
            part.facts.extend(
                task.schedule
                    .iter()
                    .map(|s| fact(FactName::LocalSchedule, s)),
            );
            part.facts.extend(
                task.environment
                    .iter()
                    .map(|e| fact(FactName::Environment, e)),
            );
            part.facts
                .extend(task.class.iter().map(|c| fact(FactName::Class, c)));
            part.facts
                .extend(task.commands.iter().map(|c| fact(FactName::Command, c)));
            part.facts.push(fact(FactName::ScheduleFile, &task.file));
            let mut reached = Vec::new();
            if let Some(class) = &task.class {
                match index.exact(class, &[]).filter(|path| kept.contains(path)) {
                    Some(path) => reached.push((name(&RUBY_FILE, path)?, class.clone())),
                    None => {
                        if missing.as_ref().is_none_or(|known| place < *known) {
                            missing = Some(place.clone());
                        }
                    }
                }
            }
            if let Some(command) = task.commands.first() {
                reached.push((name(&RUBY_APP, folder)?, command.clone()));
            }
            for (target, found) in reached {
                let item = targets
                    .entry(target)
                    .or_insert((place.clone(), found.clone()));
                if place < item.0 {
                    *item = (place.clone(), found);
                }
            }
        }
        out.entries
            .extend(missing.map(|place| entry(NO_CODE, Some(place))));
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
        part.sort();
        out.parts.push(part);
    }
    Ok(out)
}
