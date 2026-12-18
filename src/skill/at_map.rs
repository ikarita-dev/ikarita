//! The skill at `map` (15, "The skill at `map`"; D327): the first map of a
//! repository installs the skill in the folders of the agent tools that
//! the person has, and each map updates an older skill of the tool. It
//! never writes over a skill that the tool did not write, never makes the
//! folder of an agent tool, and does nothing in CI or when the person
//! turns it off.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use ikarita_model::NAME;

use super::install::{Outcome, install};
use super::mark::{Found, mark, read_skill};
use super::{home, target_in, text};
use crate::setup::in_ci;
use crate::version::Version;

/// What the skill step did for one target: installed, or updated from
/// the version `before`; or a write that failed.
#[derive(Debug, PartialEq, Eq)]
pub enum Done {
    Installed(PathBuf),
    Updated { path: PathBuf, before: String },
    Failed { path: PathBuf, message: String },
}

/// The name of the variable that turns the step off: `<NAME>_NO_SKILL`.
#[must_use]
pub fn off_variable() -> String {
    format!("{}_NO_SKILL", NAME.to_ascii_uppercase())
}

/// True when the step does nothing because of the environment: CI, or
/// the variable of `off_variable` set and not empty.
#[must_use]
pub fn turned_off(env: &[(OsString, OsString)]) -> bool {
    let off = off_variable();
    let set = env
        .iter()
        .rev()
        .find(|(key, _)| *key == *off)
        .is_some_and(|(_, value)| !value.is_empty());
    set || in_ci(env)
}

/// The targets of the step: the folder of skills of `~/.claude` and of
/// `~/.agents`, each only when that folder is there.
#[must_use]
pub fn targets(home: &Path) -> Vec<PathBuf> {
    [".claude", ".agents"]
        .iter()
        .map(|tool| home.join(tool))
        .filter(|folder| fs::metadata(folder).is_ok_and(|meta| meta.is_dir()))
        .map(|folder| target_in(&folder.join("skills")))
        .collect()
}

/// True when the mark is an older version than the tool. A mark that is
/// not a version is older.
fn older(before: &str, tool: &str) -> bool {
    match (Version::parse(before), Version::parse(tool)) {
        (Some(before), Some(tool)) => before < tool,
        (None, Some(_)) => true,
        _ => false,
    }
}

/// The step: install at the first map, update an older skill at each map.
/// The caller skips it with `--dry-run` and `--no-skill`.
#[must_use]
pub fn skill_at_map(
    env: &[(OsString, OsString)],
    folder: &Path,
    version: &str,
    first: bool,
) -> Vec<Done> {
    if turned_off(env) {
        return Vec::new();
    }
    let Some(home) = home(env, folder) else {
        return Vec::new();
    };
    let skill = text(version);
    let mut done = Vec::new();
    for path in targets(&home) {
        let write = match read_skill(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => first,
            Ok(Found::File(bytes)) => mark(&bytes).is_some_and(|before| older(&before, version)),
            _ => false,
        };
        if !write {
            continue;
        }
        match install(&path, &skill) {
            Outcome::Installed => done.push(Done::Installed(path)),
            Outcome::Updated { before } => done.push(Done::Updated { path, before }),
            Outcome::Failed { error, .. } => {
                let message = crate::messages::skill_write_failed(&path, &error).message;
                done.push(Done::Failed { path, message });
            }
            // A foreign file or a link that came between the read and the
            // write: the tool leaves it, and says nothing.
            Outcome::Foreign | Outcome::NotFile | Outcome::Unchanged { .. } => {}
        }
    }
    done
}

#[cfg(test)]
mod tests;
