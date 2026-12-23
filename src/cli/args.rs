//! The arguments of the tool (10a, "Options and usage errors", "Help and
//! version"), with its own code, because the help texts and the usage
//! errors are exact (16d). The tool checks the arguments before it runs
//! git or reads a file.

use super::listing::topic_of;
use crate::errors::ErrorMessage;
use crate::messages::{
    cannot_go_with, needs_share_argument, needs_value, option_two_times, too_many,
    too_many_positions, unknown_command, unknown_option,
};
pub use describe::{Act, Describe};
use ikarita_model::NAME;
use ikarita_share::api::is_id;
use words::{options, too_many_targets, unknown_template, valued};

/// A command of this version of the tool, with its options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// `map [--dry-run] [--no-skill] [--no-agents] [--json]`.
    Map {
        dry_run: bool,
        no_skill: bool,
        no_agents: bool,
        json: bool,
    },
    /// `check [--base <commit>] [--descriptions <fail|warn>] [--json]`.
    /// The values are checked by the command.
    Check {
        base: Option<String>,
        descriptions: Option<String>,
        json: bool,
    },
    /// `open [position] [--since <revision>] [--out <file>] [--service
    /// <address>] [--json]` (10c). The value of `--service` is checked by
    /// the command.
    Open {
        position: Option<String>,
        since: Option<String>,
        out: Option<String>,
        service: Option<String>,
        json: bool,
    },
    /// `template [doc | plain | file | custom --text <text>] [--json]` (23a,
    /// D358): the name of the template is checked here.
    Template {
        name: Option<String>,
        text: Option<String>,
        json: bool,
    },
    /// `describe <part> <text> [--by <actor>]`, `describe <part>
    /// --remove`, or `describe --stale | --import | --prune` (29b).
    Describe(Describe),
    /// `share [position] [--days <n>] [--service <address>] [--since
    /// <revision>] [--json]`, or `share --list [--json]` (10c, 14c). The
    /// values of `--days` and `--service` are checked by the command.
    Share {
        position: Option<String>,
        days: Option<String>,
        service: Option<String>,
        since: Option<String>,
        list: bool,
        json: bool,
    },
    /// `unshare <link or identifier> [--json]` (10c, 14c).
    Unshare { target: String, json: bool },
    /// `skill [--dir <folder>] [--print] [--json]` (10c).
    Skill {
        dir: Option<String>,
        print: bool,
        json: bool,
    },
    /// `hooks [--json]` (11b, D188).
    Hooks { json: bool },
    /// `hook <event> [arguments of git] [--json]`: `words` are the event
    /// and the arguments of git, without `--json` (10c, 11a).
    Hook { words: Vec<String>, json: bool },
}

/// The command of a help text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    Tool,
    Map,
    Check,
    Open,
    Template,
    Describe,
    Share,
    Unshare,
    Skill,
    Hooks,
    Hook,
}

/// What the arguments ask for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Parsed {
    Help(Topic),
    Version,
    Run(Command),
    /// A usage error; `json` is true when `--json` is anywhere in the
    /// arguments.
    Usage {
        error: ErrorMessage,
        json: bool,
    },
}

fn is_help(word: &str) -> bool {
    word == "-h" || word == "--help"
}

/// The words before `--`: the only words that can be options.
fn before_end(args: &[String]) -> &[String] {
    let end = args
        .iter()
        .position(|word| word == "--")
        .unwrap_or(args.len());
    &args[..end]
}

/// Parses the arguments after the name of the program.
#[must_use]
pub fn parse(args: &[String]) -> Parsed {
    let json = args.iter().any(|word| word == "--json");
    let usage = |error: ErrorMessage| Parsed::Usage { error, json };
    let Some(first) = args.first() else {
        return Parsed::Help(Topic::Tool);
    };
    if let Some(topic) = topic_of(first) {
        return command(topic, first, &args[1..]).unwrap_or_else(usage);
    }
    if first == "help" {
        return match args.get(1) {
            None => Parsed::Help(Topic::Tool),
            Some(word) if is_help(word) => Parsed::Help(Topic::Tool),
            Some(word) => topic_of(word).map_or_else(|| usage(unknown_command(word)), Parsed::Help),
        };
    }
    if before_end(args).iter().any(|word| is_help(word)) {
        return Parsed::Help(Topic::Tool);
    }
    if first == "--version" {
        return Parsed::Version;
    }
    usage(unknown_command(first))
}

/// The options and the arguments of one command. `--help` wins over each
/// other argument, also a wrong one.
fn command(topic: Topic, name: &str, rest: &[String]) -> Result<Parsed, ErrorMessage> {
    if before_end(rest).iter().any(|word| is_help(word)) {
        return Ok(Parsed::Help(topic));
    }
    if topic == Topic::Hook {
        // The hook takes each word: it never stops a commit with a usage
        // error (10c, D73).
        return Ok(Parsed::Run(Command::Hook {
            words: rest
                .iter()
                .filter(|word| *word != "--json")
                .cloned()
                .collect(),
            json: rest.iter().any(|word| word == "--json"),
        }));
    }
    let known = options(topic);
    let mut seen: Vec<&str> = Vec::new();
    let mut values: Vec<(&str, String)> = Vec::new();
    let mut end = false;
    // The one position of `open` (10a, "The position text").
    let mut position: Option<String> = None;
    let mut second: Option<String> = None;
    let mut words = rest.iter().peekable();
    while let Some(word) = words.next() {
        if !end && word == "--" {
            end = true;
            continue;
        }
        // An identifier of a share can start with `-` (14a).
        let share_id = topic == Topic::Unshare && is_id(word);
        if !end && !share_id && word.starts_with('-') && word.len() > 1 {
            let (option, inline) = word
                .split_once('=')
                .map_or((word.as_str(), None), |(option, value)| {
                    (option, Some(value))
                });
            if let Some((option, example)) =
                valued(topic).iter().find(|(known, _)| *known == option)
            {
                // The value is the word after the option, unless that word
                // is an option too; a value that starts with `-` is given
                // as `--dir=-x`.
                let value = match inline {
                    Some(value) => Some(value.to_owned()),
                    None => words.next_if(|next| !next.starts_with('-')).cloned(),
                };
                let value = value
                    .filter(|value| !value.is_empty())
                    .ok_or_else(|| needs_value(name, option, &example.replace("{name}", NAME)))?;
                if values.iter().any(|(known, _)| known == option) {
                    return Err(option_two_times(option));
                }
                values.push((option, value));
                continue;
            }
            let Some(option) = known.iter().find(|option| **option == word) else {
                let shown = match word.split_once('=') {
                    Some((option, _)) if !known.contains(&option) => option,
                    _ => word.as_str(),
                };
                return Err(unknown_option(shown, name));
            };
            if seen.contains(option) {
                return Err(option_two_times(option));
            }
            seen.push(option);
            continue;
        }
        // `describe` takes a part, then a text.
        if topic == Topic::Describe && position.is_some() {
            if second.is_some() {
                return Err(describe::too_many(word));
            }
            second = Some(word.clone());
            continue;
        }
        if matches!(
            topic,
            Topic::Describe | Topic::Open | Topic::Share | Topic::Unshare | Topic::Template
        ) {
            if position.is_some() {
                return Err(if topic == Topic::Unshare {
                    too_many_targets(word)
                } else {
                    too_many_positions(name, word)
                });
            }
            position = Some(word.clone());
            continue;
        }
        return Err(too_many(name, word));
    }
    let has = |option: &str| seen.contains(&option);
    let value = |option: &str| {
        values
            .iter()
            .find(|(known, _)| *known == option)
            .map(|(_, value)| value.clone())
    };
    Ok(Parsed::Run(match topic {
        Topic::Skill => {
            let dir = value("--dir");
            if has("--print") && dir.is_some() {
                return Err(cannot_go_with(name, "--print", "--dir"));
            }
            Command::Skill {
                dir,
                print: has("--print"),
                json: has("--json"),
            }
        }
        Topic::Open => {
            // The page of `--out` sends nothing to a service (D192).
            if value("--out").is_some() && value("--service").is_some() {
                return Err(cannot_go_with(name, "--service", "--out"));
            }
            Command::Open {
                position,
                since: value("--since"),
                out: value("--out"),
                service: value("--service"),
                json: has("--json"),
            }
        }
        Topic::Share => {
            let list = has("--list");
            if list {
                if let Some(other) = ["--days", "--service", "--since"]
                    .into_iter()
                    .find(|option| value(option).is_some())
                {
                    return Err(cannot_go_with(name, "--list", other));
                }
                if position.is_some() {
                    return Err(cannot_go_with(name, "--list", "a position"));
                }
            }
            Command::Share {
                position,
                days: value("--days"),
                service: value("--service"),
                since: value("--since"),
                list,
                json: has("--json"),
            }
        }
        Topic::Template => {
            let text = value("--text");
            match position.as_deref() {
                None | Some("doc" | "plain" | "custom" | "file") => {}
                Some(other) => return Err(unknown_template(other)),
            }
            if text.is_some() && position.as_deref() != Some("custom") {
                return Err(cannot_go_with(
                    name,
                    "--text",
                    "a template that is not custom",
                ));
            }
            if text.is_none() && position.as_deref() == Some("custom") {
                return Err(needs_value(name, "--text", "'// {description}'"));
            }
            Command::Template {
                name: position,
                text,
                json: has("--json"),
            }
        }
        Topic::Describe => Command::Describe(describe::describe(
            &seen,
            (position, second, value("--by")),
        )?),
        Topic::Unshare => Command::Unshare {
            target: position.ok_or_else(needs_share_argument)?,
            json: has("--json"),
        },
        Topic::Map => Command::Map {
            dry_run: has("--dry-run"),
            no_skill: has("--no-skill"),
            no_agents: has("--no-agents"),
            json: has("--json"),
        },
        Topic::Hooks => Command::Hooks {
            json: has("--json"),
        },
        Topic::Check | Topic::Tool | Topic::Hook => Command::Check {
            base: value("--base"),
            descriptions: value("--descriptions"),
            json: has("--json"),
        },
    }))
}

mod describe;
#[cfg(test)]
mod tests;
mod words;
