//! The skill (15): the text that tells an agent how to use the tool. The
//! binary holds the text of `skill/SKILL.md`; this module gives it with
//! the name and the version, the targets where `skill` installs it, and
//! the note `skill-outdated` of `map` and `open`.

pub mod at_map;
pub mod install;
pub mod mark;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use ikarita_model::NAME;

use crate::messages::Notice;

/// The text of the skill, with the tokens `{{NAME}}` and `{{VERSION}}`.
const SOURCE: &str = include_str!("../skill/SKILL.md");

/// The name of the file of the skill in its folder.
const FILE: &str = "SKILL.md";

/// The text of the skill: `{{NAME}}` is the name of the tool, and
/// `{{VERSION}}` is the version. No other change is made (15).
#[must_use]
pub fn text(version: &str) -> String {
    SOURCE
        .replace("{{NAME}}", NAME)
        .replace("{{VERSION}}", version)
}

/// The absolute form of a path from the current folder, with each `.`
/// removed. No symbolic link is resolved.
#[must_use]
pub fn absolute(folder: &Path, path: &Path) -> PathBuf {
    folder.join(path).components().collect()
}

/// The target in a folder of skills: `<folder>/<name>/SKILL.md`.
#[must_use]
pub fn target_in(folder: &Path) -> PathBuf {
    folder.join(NAME).join(FILE)
}

/// The home folder: `HOME` when it is set and not empty, as an absolute
/// path from the current folder.
#[must_use]
pub fn home(env: &[(OsString, OsString)], folder: &Path) -> Option<PathBuf> {
    let value = env
        .iter()
        .rev()
        .find(|(key, _)| key == "HOME")
        .map(|(_, value)| value)?;
    (!value.is_empty()).then(|| absolute(folder, Path::new(value)))
}

/// The default targets, in their order (15, D149): the folder of skills
/// of `~/.claude` when `~/.claude` is a folder, and the one of
/// `~/.agents`.
#[must_use]
pub fn default_targets(home: &Path) -> Vec<PathBuf> {
    let mut targets = Vec::new();
    let claude = home.join(".claude");
    if fs::metadata(&claude).is_ok_and(|meta| meta.is_dir()) {
        targets.push(target_in(&claude.join("skills")));
    }
    targets.push(target_in(&home.join(".agents/skills")));
    targets
}

/// The note `skill-outdated` (10d) for each default target that holds a
/// file of the tool whose mark is not this version (15, "A new version of
/// the tool"). With no `HOME`, no note. A symbolic link is not a file of
/// the tool. It reads at most 64 KiB of each of two files, and changes
/// nothing.
#[must_use]
pub fn outdated(env: &[(OsString, OsString)], folder: &Path, version: &str) -> Vec<Notice> {
    let Some(home) = home(env, folder) else {
        return Vec::new();
    };
    default_targets(&home)
        .into_iter()
        .filter_map(|path| {
            let mark::Found::File(bytes) = mark::read_skill(&path).ok()? else {
                return None;
            };
            let before = mark::mark(&bytes)?;
            (before != version).then(|| crate::messages::skill_outdated(&path, &before, version))
        })
        .collect()
}

#[cfg(test)]
mod tests;
