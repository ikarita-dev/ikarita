//! The rule of the descriptions in `check` (10b, D342, D343): with a
//! base commit, each part that the change since that commit touches and
//! that has no description fails the check, or only warns in the mode
//! `warn`. With no base, the rule does not run, and in CI a note says why.
//! Before a description template (D354), the rule only warns: one line
//! counts the parts and names `<name> template`.

use std::ffi::OsString;

use ikarita_git::Side;
use ikarita_model::{Map, NAME};
use serde::Serialize;

use crate::descriptions::{Change, Missing, count_and_command, missing};
use crate::errors::ErrorMessage;
use crate::messages::{
    bad_mode, base_is_zero, base_not_found, base_variable, descriptions_not_checked, mode_variable,
    no_base_given, of_git,
};
use crate::output::Output;
use crate::repository::Repository;
use crate::settings::Template;
use crate::setup::in_ci;

/// What a missing description does to the exit code of `check`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Fail,
    Warn,
}

/// The result of the rule, for the text and the JSON of `check`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Descriptions {
    /// True when the rule ran: a base commit was found.
    pub checked: bool,
    /// The full hash of the base commit.
    pub base: Option<String>,
    pub mode: Mode,
    /// Why the rule did not run.
    pub reason: Option<String>,
    /// The template of `<name>.toml`; with none, the rule never fails.
    pub template: Option<Template>,
    pub missing: Vec<Missing>,
}

impl Descriptions {
    /// True when the rule fails the check: only after a template.
    #[must_use]
    pub fn fails(&self) -> bool {
        self.template.is_some() && self.mode == Mode::Fail && !self.missing.is_empty()
    }
}

fn var<'e>(env: &'e [(OsString, OsString)], name: &str) -> Option<&'e OsString> {
    env.iter()
        .rev()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
}

/// The mode: the option `--descriptions`, else the variable
/// `<NAME>_DESCRIPTIONS` when it is set and not empty, else `fail`.
///
/// # Errors
///
/// `usage` for a value that is not `fail` or `warn`.
pub fn mode_of(option: Option<&str>, env: &[(OsString, OsString)]) -> Result<Mode, ErrorMessage> {
    let variable = mode_variable();
    let (source, value) = match option {
        Some(value) => ("--descriptions".to_owned(), value.to_owned()),
        None => match var(env, &variable).filter(|value| !value.is_empty()) {
            Some(value) => (variable, value.to_string_lossy().into_owned()),
            None => return Ok(Mode::Fail),
        },
    };
    match value.as_str() {
        "fail" => Ok(Mode::Fail),
        "warn" => Ok(Mode::Warn),
        _ => Err(bad_mode(&source, &value)),
    }
}

/// The base as the person gave it: the option `--base`, else the
/// variable `<NAME>_BASE` when it is set (also empty: the CI job of an
/// event with no base sets it empty). `None` when neither is given.
#[must_use]
pub fn base_of(option: Option<&str>, env: &[(OsString, OsString)]) -> Option<String> {
    option
        .map(str::to_owned)
        .or_else(|| var(env, &base_variable()).map(|value| value.to_string_lossy().into_owned()))
}

/// Runs the rule on the map of the working folder.
///
/// # Errors
///
/// `git-failed` when a call of git fails.
pub fn check_descriptions(
    repository: &Repository,
    map: &Map,
    (base, mode, template): (Option<&str>, Mode, Option<Template>),
    env: &[(OsString, OsString)],
    output: &mut Output,
) -> Result<Descriptions, ErrorMessage> {
    let mut result = Descriptions {
        checked: false,
        base: None,
        mode,
        reason: None,
        template,
        missing: Vec::new(),
    };
    let reason = match base.map(str::trim) {
        None if !in_ci(env) => return Ok(result),
        None | Some("") => no_base_given(),
        Some(text) if text.bytes().all(|byte| byte == b'0') => base_is_zero(),
        Some(text) => {
            let git = repository.git();
            let root = &repository.root;
            match git.commit_of(root, text).map_err(|error| of_git(&error))? {
                Some(commit) => {
                    let change = Change::new(git, root, Some(commit.clone()), Side::Working)
                        .map_err(|error| of_git(&error))?;
                    result.missing =
                        missing(map, &change, template).map_err(|error| of_git(&error))?;
                    result.base = Some(commit);
                    result.checked = true;
                    return Ok(result);
                }
                None => base_not_found(text),
            }
        }
    };
    output.note(descriptions_not_checked(&reason));
    result.reason = Some(reason);
    Ok(result)
}

/// The lines of the rule in the text output of `check`, when a part has
/// no description: before a template, one warning that counts them and
/// names `<name> template`; after it, one line for each part.
#[must_use]
pub fn text(result: &Descriptions) -> String {
    if result.missing.is_empty() {
        return String::new();
    }
    if result.template.is_none() {
        return format!("warning: {}\n", count_and_command(result.missing.len()));
    }
    let word = match result.mode {
        Mode::Fail => "error",
        Mode::Warn => "warning",
    };
    let mut text = String::new();
    for part in &result.missing {
        text.push_str(&format!("{word}: no description: {}\n", part.line_text()));
    }
    match result.mode {
        Mode::Fail => text.push_str(&format!(
            "To make this a warning, set the variable {} to warn (on GitHub: a variable of the repository), or run \"{NAME} check --descriptions warn\".\n",
            mode_variable()
        )),
        Mode::Warn => text.push_str("This is only a warning (the mode warn): the check does not fail on it.\n"),
    }
    text
}
