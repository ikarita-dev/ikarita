//! `<name> skill` (15, 10c): installs the skill text that is inside the
//! binary in each target, or prints it with `--print`. It needs no git
//! repository, uses no network and asks no question.

use std::ffi::OsStr;
use std::path::Path;

use ikarita_model::NAME;
use serde::Serialize;

use super::Run;
use crate::errors::ErrorMessage;
use crate::messages::{no_home, skill_foreign, skill_not_file, skill_write_failed};
use crate::output::{Warning, json_document};
use crate::shown::shown;
use crate::skill::install::{Outcome, install};
use crate::skill::{absolute, default_targets, home, target_in, text};

#[derive(Serialize)]
struct Target {
    path: String,
    result: &'static str,
    before: Option<String>,
    message: Option<String>,
}

#[derive(Serialize)]
struct SkillResult<'a> {
    version: &'a str,
    text: Option<String>,
    targets: Vec<Target>,
    warnings: &'a [Warning],
}

/// Runs `skill`. Gives the exit code: 0 when each target is installed,
/// updated or unchanged; 2 when a target is refused or failed.
///
/// # Errors
///
/// `no-home` when `HOME` is not set and no `--dir` is given.
pub fn skill(
    run: &mut Run,
    dir: Option<&OsStr>,
    print: bool,
    json: bool,
) -> Result<i32, ErrorMessage> {
    let skill_text = text(run.version);
    if print {
        if json {
            let result = SkillResult {
                version: run.version,
                text: Some(skill_text),
                targets: Vec::new(),
                warnings: run.output.warnings(),
            };
            let document = json_document("skill", &result);
            run.output.result(&document);
        } else {
            run.output.result(&skill_text);
        }
        return Ok(0);
    }
    let targets = match dir {
        Some(dir) => vec![target_in(&absolute(run.folder, Path::new(dir)))],
        None => default_targets(&home(run.env, run.folder).ok_or_else(no_home)?),
    };
    let mut lines = String::new();
    let mut results = Vec::new();
    let mut code = 0;
    for path in targets {
        let outcome = install(&path, &skill_text);
        let error = error_of(&path, &outcome);
        match &error {
            Some(error) => {
                run.output.error(error);
                code = 2;
            }
            None => lines.push_str(&line(&path, &outcome, run.version)),
        }
        results.push(Target {
            path: path.to_string_lossy().into_owned(),
            result: outcome.word(),
            before: outcome.before().map(str::to_owned),
            message: error.map(|error| error.message),
        });
    }
    if json {
        let result = SkillResult {
            version: run.version,
            text: None,
            targets: results,
            warnings: run.output.warnings(),
        };
        let document = json_document("skill", &result);
        run.output.result(&document);
    } else {
        run.output.result(&lines);
    }
    Ok(code)
}

/// The error line of a target that is refused or failed.
fn error_of(path: &Path, outcome: &Outcome) -> Option<ErrorMessage> {
    match outcome {
        Outcome::Foreign => Some(skill_foreign(path)),
        Outcome::NotFile => Some(skill_not_file(path)),
        Outcome::Failed { error, .. } => Some(skill_write_failed(path, error)),
        Outcome::Installed | Outcome::Updated { .. } | Outcome::Unchanged { .. } => None,
    }
}

/// The result line of a target that is installed, updated or unchanged
/// (15, "What it prints"), with no prefix.
fn line(path: &Path, outcome: &Outcome, version: &str) -> String {
    let path = shown(&path.to_string_lossy());
    match outcome {
        Outcome::Installed => {
            format!("Installed the skill for {NAME} {version} at {path}.\n")
        }
        Outcome::Updated { before } => {
            let before = shown(before);
            format!("Updated the skill at {path} from {NAME} {before} to {version}.\n")
        }
        _ => format!("The skill at {path} is already the skill of {NAME} {version}.\n"),
    }
}
