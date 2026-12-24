use ikarita_model::Place;

use super::{Task, What, short};
use crate::kinds::LARAVEL_SCHEDULE;
use crate::parse::{Base, HOLE, Link, Value};

/// The calls of a schedule of Laravel whose text is a part of its time,
/// besides each call that starts with `every`.
const TIMES: [&str; 32] = [
    "cron",
    "hourly",
    "hourlyAt",
    "daily",
    "at",
    "dailyAt",
    "twiceDaily",
    "twiceDailyAt",
    "weekly",
    "weeklyOn",
    "monthly",
    "monthlyOn",
    "twiceMonthly",
    "lastDayOfMonth",
    "daysOfMonth",
    "quarterly",
    "quarterlyOn",
    "yearly",
    "yearlyOn",
    "weekdays",
    "weekends",
    "mondays",
    "tuesdays",
    "wednesdays",
    "thursdays",
    "fridays",
    "saturdays",
    "sundays",
    "days",
    "between",
    "unlessBetween",
    "timezone",
];

/// True for a call that sets the time of a schedule.
pub(crate) fn is_time(name: &str) -> bool {
    TIMES.contains(&name) || (name.starts_with("every") && name.len() > 5)
}

/// What the calls after a job, or before a group, set.
#[derive(Clone, Debug, Default)]
pub(crate) struct Times {
    written: Vec<String>,
    environments: Vec<String>,
    name: Option<String>,
    /// True for a time that the code makes when it runs.
    open: bool,
}

impl Times {
    pub(crate) fn add(&mut self, link: &Link) {
        if let Some(written) = &link.written {
            // `dailyAt($time)`, `cron(config('x'))`.
            let arguments = written.split_once('(').map_or("", |(_, rest)| rest);
            self.open |= arguments.contains(['$', '(']);
            self.written.push(written.clone());
        } else if link.is("environments") {
            let texts = link.args.iter().flat_map(|arg| arg.value.texts());
            self.environments.extend(texts.map(str::to_owned));
        } else if (link.is("name") || link.is("description"))
            && let Some(name) = link.args.first().and_then(|arg| arg.value.text())
        {
            self.name = Some(name.to_owned());
        }
    }
}

/// The class of `X::class`, `new X(…)` and `[X::class, 'run']`.
fn class_of(value: &Value) -> Option<String> {
    match value {
        Value::Class(name) => Some(name.clone()),
        Value::Chain(chain) => match &chain.base {
            Base::New(name) if chain.links.len() == 1 => Some(name.clone()),
            _ => None,
        },
        Value::List(items) => class_of(&items.first()?.value),
        _ => None,
    }
}

/// The job of `command`, `job`, `call` or `exec`; `Err` for one whose code
/// or time is not in the text (31f).
pub(crate) fn task(link: &Link, times: &Times, place: Place) -> Option<Result<Task, Place>> {
    let first = link.args.first().map(|arg| &arg.value);
    let class = first.and_then(class_of);
    let text = first.and_then(Value::text);
    let closure = matches!(first, Some(Value::Closure(_)));
    let (what, label) = match (link.name.as_str(), class, text) {
        ("command" | "job" | "call", Some(class), _) => {
            let label = short(&class);
            (What::Class(class), label)
        }
        ("job" | "call", None, _) if closure => {
            let line = place.line.unwrap_or(0);
            (What::Code, format!("closure at line {line}"))
        }
        // `call('App\Clean@run')`.
        ("call", None, Some(text)) => {
            let class = text.split('@').next().unwrap_or(text).trim_matches('\\');
            (What::Class(class.to_owned()), short(class))
        }
        ("command" | "exec", None, Some(text)) => {
            let word = text.split_whitespace().next().unwrap_or(text);
            (
                What::Command(text.to_owned()),
                word.rsplit('/').next().unwrap_or(word).to_owned(),
            )
        }
        ("command" | "job" | "call" | "exec", None, _) => return Some(Err(place)),
        _ => return None,
    };
    if times.open || label.is_empty() || label.contains(HOLE) {
        return Some(Err(place));
    }
    Some(Ok(Task {
        kind: &LARAVEL_SCHEDULE,
        label: times.name.clone().unwrap_or(label),
        what,
        schedule: (!times.written.is_empty()).then(|| times.written.join("->")),
        environments: times.environments.clone(),
        place,
    }))
}
