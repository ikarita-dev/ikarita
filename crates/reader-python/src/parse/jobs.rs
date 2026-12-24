use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::expr::Expr;
use super::walk::Walk;
use super::{Arguments, arguments, bare, children, fixed_text, line_of, text};

/// The library that starts a job (32g, D635).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Timer {
    Celery,
    Scheduler,
    Airflow,
}

/// One schedule that the code declares.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Planned {
    pub timer: Timer,
    /// The name that the code gives it.
    pub label: Option<String>,
    /// The function that it runs; `Other` for the file itself.
    pub task: Expr,
    /// The time as the code writes it; `None` for a time that no fixed text
    /// says.
    pub time: Option<String>,
    pub line: u32,
}

/// The names of the setting that holds the schedules of Celery beat.
const BEAT: [&str; 3] = [
    "beat_schedule",
    "CELERY_BEAT_SCHEDULE",
    "CELERYBEAT_SCHEDULE",
];
/// The functions that make a time.
const TIMES: [&str; 9] = [
    "crontab",
    "timedelta",
    "schedule",
    "solar",
    "CronTrigger",
    "IntervalTrigger",
    "from_crontab",
    "CronTriggerTimetable",
    "CronDataIntervalTimetable",
];
/// The arguments of `add_job` that are no time.
const OPTIONS: [&str; 14] = [
    "func",
    "trigger",
    "id",
    "name",
    "args",
    "kwargs",
    "replace_existing",
    "max_instances",
    "coalesce",
    "misfire_grace_time",
    "next_run_time",
    "jobstore",
    "executor",
    "timezone",
];
/// The most schedules of one file.
const JOBS: usize = 2_000;

/// True for an expression of fixed values: numbers, texts, and the calls
/// that make a time.
fn is_fixed(node: Node<'_>, source: &str) -> bool {
    let mut todo = vec![node];
    while let Some(node) = todo.pop() {
        match node.kind() {
            "integer" | "float" | "true" | "false" | "none" => {}
            "string" if fixed_text(node, source).is_some() => {}
            "binary_operator"
            | "unary_operator"
            | "parenthesized_expression"
            | "list"
            | "tuple" => todo.extend(children(node)),
            "call" => {
                let function = node.child_by_field_name("function");
                let name = function.map_or("", |function| text(function, source));
                if !TIMES.contains(&name.rsplit('.').next().unwrap_or(name)) {
                    return false;
                }
                let given = arguments(node, source);
                todo.extend(given.plain);
                todo.extend(given.named.into_iter().map(|(_, value)| value));
            }
            _ => return false,
        }
    }
    true
}

/// The text of a time on one line; a number of seconds in words.
fn time(node: Node<'_>, source: &str) -> Option<String> {
    let node = bare(node);
    if !is_fixed(node, source) || node.kind() == "none" {
        return None;
    }
    if let Some(fixed) = fixed_text(node, source) {
        return Some(fixed);
    }
    let written = text(node, source);
    Some(match node.kind() {
        "integer" | "float" => {
            let number = written.strip_suffix(".0").unwrap_or(written);
            format!("each {number} s")
        }
        _ => written.split_whitespace().collect::<Vec<_>>().join(" "),
    })
}

impl Walk<'_> {
    fn planned(&mut self, planned: Planned) {
        if self.file.jobs.len() < JOBS {
            self.file.jobs.push(planned);
        }
    }

    fn uses(&self, package: &str) -> bool {
        self.file.imports.iter().any(|import| {
            let first = import.module.split('.').next();
            import.level == 0 && first.is_some_and(|first| first.contains(package))
        })
    }

    /// `app.conf.beat_schedule = { … }`, also one of its keys.
    pub(super) fn beat(&mut self, left: Node<'_>, right: Node<'_>) {
        let last = |node| {
            let name = text(node, self.source);
            name.rsplit('.').next().unwrap_or(name)
        };
        let value = left.child_by_field_name("value");
        match left.kind() {
            "identifier" | "attribute" if BEAT.contains(&last(left)) => {
                self.beats(right);
            }
            "subscript" if value.is_some_and(|value| BEAT.contains(&last(value))) => {
                let key = left.child_by_field_name("subscript");
                let key = key.and_then(|key| fixed_text(key, self.source));
                self.beat_of(key, right);
            }
            // `CELERY = {"beat_schedule": { … }}`
            "identifier" if last(left).starts_with("CELERY") => {
                if let Some(inner) = self.value(right, "beat_schedule") {
                    self.beats(inner);
                }
            }
            _ => {}
        }
    }

    /// The value of a key of a dictionary.
    fn value<'t>(&self, map: Node<'t>, key: &str) -> Option<Node<'t>> {
        let map = bare(map);
        if map.kind() != "dictionary" {
            return None;
        }
        children(map).into_iter().find_map(|pair| {
            let name = fixed_text(pair.child_by_field_name("key")?, self.source)?;
            (name == key).then(|| pair.child_by_field_name("value"))?
        })
    }

    /// Each entry of a dictionary of schedules.
    pub(super) fn beats(&mut self, map: Node<'_>) {
        let map = bare(map);
        if map.kind() != "dictionary" {
            // `{}` of a class, or a function that makes them.
            if map.kind() == "call" {
                self.beat_of(None, map);
            }
            return;
        }
        for pair in children(map) {
            match (
                pair.child_by_field_name("key"),
                pair.child_by_field_name("value"),
            ) {
                (Some(key), Some(value)) => {
                    let key = fixed_text(key, self.source);
                    self.beat_of(key, value);
                }
                _ => self.beat_of(None, pair),
            }
        }
    }

    fn beat_of(&mut self, label: Option<String>, value: Node<'_>) {
        let task = self.value(value, "task");
        let written = self.value(value, "schedule");
        let task = task.map_or(Expr::Other, |task| self.eval(|eval| eval.expr(task)));
        self.planned(Planned {
            timer: Timer::Celery,
            time: written
                .and_then(|node| time(node, self.source))
                .filter(|_| label.is_some()),
            label,
            task,
            line: line_of(value),
        });
    }

    /// The calls that declare a schedule. `def` is the function below a
    /// decorator.
    pub(super) fn job(&mut self, call: Node<'_>, full: &str, def: Option<&str>, in_loop: bool) {
        let last = full.rsplit('.').next().unwrap_or(full);
        let source = self.source;
        match last {
            "update" if full.ends_with("conf.update") => {
                let given = arguments(call, source);
                if let Some(map) = given.of(&["beat_schedule"]) {
                    self.beats(map);
                }
            }
            "add_periodic_task" => {
                let given = arguments(call, source);
                let (Some(when), Some(task)) = (given.at(0, &["schedule"]), given.at(1, &["sig"]))
                else {
                    return;
                };
                let task = self.eval(|eval| eval.expr(task));
                let named = given.of(&["name"]);
                self.planned(Planned {
                    timer: Timer::Celery,
                    label: named.and_then(|name| fixed_text(name, source)),
                    task,
                    time: time(when, source).filter(|_| !in_loop),
                    line: line_of(call),
                });
            }
            "add_job" | "scheduled_job" if self.uses("apscheduler") => {
                self.scheduler(call, last == "add_job", def, in_loop);
            }
            "DAG" | "dag" if full.starts_with("airflow.") => {
                let given = arguments(call, source);
                let Some(when) = given.of(&["schedule", "schedule_interval", "timetable"]) else {
                    return;
                };
                // No time: a person or the data starts it, or it runs once.
                let once = fixed_text(when, source).is_some_and(|text| text == "@once");
                if once || matches!(bare(when).kind(), "none" | "list") {
                    return;
                }
                let id = given.at(0, &["dag_id"]);
                let id = match id {
                    Some(id) => fixed_text(id, source),
                    None => def.map(str::to_owned),
                };
                self.planned(Planned {
                    timer: Timer::Airflow,
                    time: time(when, source).filter(|_| !in_loop && id.is_some()),
                    label: id,
                    task: Expr::Other,
                    line: line_of(call),
                });
            }
            _ => {}
        }
    }

    /// `scheduler.add_job(f, "cron", hour=3)`.
    fn scheduler(&mut self, call: Node<'_>, adds: bool, def: Option<&str>, in_loop: bool) {
        let source = self.source;
        let given: Arguments<'_, '_> = arguments(call, source);
        let first = usize::from(adds);
        let Some(trigger) = given.at(first, &["trigger"]).map(bare) else {
            // It runs one time, now.
            return;
        };
        let word = fixed_text(trigger, source);
        let name = text(trigger, source);
        if word.as_deref() == Some("date") || name.contains("DateTrigger") {
            return;
        }
        let when = match word {
            Some(word) => {
                let times: Vec<_> = given
                    .named
                    .iter()
                    .filter(|(name, _)| !OPTIONS.contains(name))
                    .collect();
                let fixed = times.iter().all(|(_, value)| is_fixed(*value, source));
                let list: Vec<String> = times
                    .iter()
                    .map(|(name, value)| format!("{name}={}", text(*value, source)))
                    .collect();
                fixed.then(|| format!("{word}({})", list.join(", ")))
            }
            None => time(trigger, source),
        };
        let task = match (adds, def) {
            (true, _) => given
                .at(0, &["func"])
                .map_or(Expr::Other, |node| self.eval(|eval| eval.expr(node))),
            (false, Some(def)) => Expr::Name(def.to_owned()),
            (false, None) => return,
        };
        let fixed = |name: &str| {
            let node = given.of(&[name])?;
            fixed_text(node, source)
        };
        self.planned(Planned {
            timer: Timer::Scheduler,
            label: fixed("id").or_else(|| fixed("name")),
            task,
            time: when.filter(|_| !in_loop),
            line: line_of(call),
        });
    }

    /// The decorators of a function that declare a schedule.
    pub(super) fn timed(&mut self, node: Node<'_>) {
        let name = node
            .child_by_field_name("definition")
            .and_then(|definition| definition.child_by_field_name("name"))
            .map(|name| text(name, self.source).to_owned());
        for decorator in children(node) {
            let Some(call) = children(decorator)
                .first()
                .copied()
                .filter(|inner| decorator.kind() == "decorator" && inner.kind() == "call")
            else {
                continue;
            };
            let function = call.child_by_field_name("function");
            let full = function.and_then(|function| self.names.full(function, self.source));
            if let Some(full) = full {
                self.job(call, &full, name.as_deref(), false);
            }
        }
    }
}
