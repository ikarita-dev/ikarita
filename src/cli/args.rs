//! The arguments of the tool (10a, "Options and usage errors", "Help and
//! version"), with its own code, because the help texts and the usage
//! errors are exact (16d). The tool checks the arguments before it runs
//! git or reads a file.

use crate::errors::ErrorMessage;
use crate::messages::{option_two_times, too_many, unknown_command, unknown_option};

/// A command of this version of the tool, with its options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// `map [--dry-run] [--json]`.
    Map { dry_run: bool, json: bool },
    /// `check [--json]`.
    Check { json: bool },
}

/// The command of a help text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    Tool,
    Map,
    Check,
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

/// The options that a command takes: each is a flag with no value.
fn options(topic: Topic) -> &'static [&'static str] {
    match topic {
        Topic::Map => &["--dry-run", "--json"],
        Topic::Check => &["--json"],
        Topic::Tool => &[],
    }
}

fn topic_of(word: &str) -> Option<Topic> {
    match word {
        "map" => Some(Topic::Map),
        "check" => Some(Topic::Check),
        _ => None,
    }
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
    let known = options(topic);
    let mut seen: Vec<&str> = Vec::new();
    let mut end = false;
    for word in rest {
        if !end && word == "--" {
            end = true;
            continue;
        }
        if !end && word.starts_with('-') && word.len() > 1 {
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
        return Err(too_many(name, word));
    }
    let has = |option: &str| seen.contains(&option);
    Ok(Parsed::Run(match topic {
        Topic::Map => Command::Map {
            dry_run: has("--dry-run"),
            json: has("--json"),
        },
        Topic::Check | Topic::Tool => Command::Check {
            json: has("--json"),
        },
    }))
}

#[cfg(test)]
mod tests;
