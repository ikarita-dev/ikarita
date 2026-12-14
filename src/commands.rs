//! The commands `map` and `check` (10b), and what they share: the map of
//! the working folder, the version rule of the README, and the shapes of
//! their JSON results (10d).

pub mod check;
pub mod map;
pub mod skill;

use std::ffi::OsString;
use std::fs;
use std::path::Path;

use ikarita_core::{CoreMap, MapFile, map_files, map_tree};
use ikarita_exec::LanguageRunner;
use ikarita_model::{Map, Reader, RunError};
use serde::Serialize;

use crate::errors::ErrorMessage;
use crate::folder::{FolderFile, Kind, answerable_by_git, prefix};
use crate::messages::{internal, map_folder_ignored};
use crate::output::Output;
use crate::repository::Repository;
use crate::version::{MapVersion, readme_version};

/// What a command gets from the run of the tool.
pub struct Run<'r, 'o> {
    /// The current folder.
    pub folder: &'r Path,
    pub env: &'r [(OsString, OsString)],
    /// The version of the tool.
    pub version: &'r str,
    pub output: &'r mut Output<'o>,
}

impl Run<'_, '_> {
    /// The value of a variable of the environment.
    #[must_use]
    pub fn var(&self, name: &str) -> Option<&OsString> {
        self.env
            .iter()
            .rev()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value)
    }
}

/// The map of the working folder (10b, "Make the map of the working
/// folder"), and its map files with the version of the tool.
///
/// # Errors
///
/// The error of a reader or of the core.
pub fn map_now(
    repository: &Repository,
    run: &Run,
) -> Result<(CoreMap, Vec<MapFile>), ErrorMessage> {
    let tree = repository.tree();
    let runner = LanguageRunner::with_path(&tree.root, run.var("PATH").cloned())
        .map(|runner| runner.with_files(&tree.files))
        .map_err(|error| match error {
            RunError::Internal { message } => internal(&message),
            RunError::MissingCommand { command } => {
                internal(&format!("the command \"{command}\" was not found"))
            }
            RunError::CommandFailed {
                command, message, ..
            } => internal(&format!("\"{command}\" failed: {message}")),
        })?;
    let readers = crate::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let made = map_tree(&tree, &readers, &runner).map_err(|error| ErrorMessage::of_core(&error))?;
    let files = map_files(&made.map, run.version);
    Ok((made, files))
}

/// The warning `map-folder-ignored` (10d) when git ignores a map file:
/// then the map cannot be committed, and `check` does not see it. It
/// names the first such path. A path in the list of the working folder is
/// not ignored, so git runs (one call) only for the map files that are
/// not in the list, and only for those that git can answer for: with no
/// symbolic link and no other git repository on the way. The warning is
/// only a help: when git still refuses, there is no warning, and the
/// result of the command does not change.
pub fn warn_when_ignored(repository: &Repository, files: &[MapFile], output: &mut Output) {
    let root = &repository.root;
    let mut absent: Vec<String> = files
        .iter()
        .map(|file| format!("{}{}", prefix(), file.path))
        .filter(|path| repository.paths.binary_search(path).is_err())
        .filter(|path| answerable_by_git(root, path))
        .collect();
    if absent.is_empty() {
        return;
    }
    absent.sort();
    if let Some(first) = repository
        .ignored(&absent)
        .ok()
        .and_then(|ignored| ignored.into_iter().min())
    {
        output.warning(map_folder_ignored(&first));
    }
}

/// The path of the README of the map, from the root.
#[must_use]
pub fn readme_path() -> String {
    format!("{}README.md", prefix())
}

/// The version of the README of the tree (09a: the tool looks only at
/// the files of the tree), when the README is a file of the tool and has
/// `x-<name>-version`. `listed` are the files of the tree in the folder.
#[must_use]
pub fn readme_version_of_tree(root: &Path, listed: &[FolderFile]) -> Option<MapVersion> {
    let readme = readme_path();
    listed
        .iter()
        .find(|file| file.path == readme && file.kind == Kind::Own)?;
    readme_version(&String::from_utf8_lossy(&fs::read(root.join(readme)).ok()?))
}

/// The counts of the parts: all parts, the code parts, and the code parts
/// with no description (07a).
#[must_use]
pub fn part_counts(map: &Map) -> (usize, usize, usize) {
    let code: Vec<_> = map
        .parts
        .iter()
        .filter(|part| !part.kind.is_data_store())
        .collect();
    let none = code
        .iter()
        .filter(|part| part.description.is_none())
        .count();
    (map.parts.len(), code.len(), none)
}

/// One action of the setup (10d). The setup comes with build step 14;
/// until then the list is always empty.
#[derive(Serialize)]
pub struct SetupAction {
    pub action: &'static str,
    pub path: Option<String>,
    pub done: bool,
}

/// The result of the check of the hooks (10d), before build step 14
/// adds the check.
pub const HOOKS_NOT_CHECKED: &str = "not-checked";

/// One line of text output: the word in a field of 9 characters, one
/// space, and the path, with the escapes of the characters that cannot
/// be printed (10a, 10b).
#[must_use]
pub fn file_line(word: &str, path: &str) -> String {
    format!("{word} {}\n", crate::shown::shown(path))
}
