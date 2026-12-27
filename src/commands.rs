//! The commands `map` and `check` (10b), and what they share: the map of
//! the working folder, the version rule of the README, and the shapes of
//! their JSON results (10d).

pub mod check;
pub mod check_descriptions;
pub mod comment;
pub mod describe;
pub mod first_map;
pub mod hooks;
pub mod map;
pub mod now;
pub mod open;
pub mod share;
pub mod skill;
mod to_commit;
pub mod unshare;

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use ikarita_core::{CoreMap, FileBytes, MapFile, map_files, map_folder, map_tree};
use ikarita_exec::LanguageRunner;
use ikarita_model::{FromFiles, Map, Reader, RunError};
use serde::Serialize;

use crate::code_tree::CodeTree;
use crate::description_file::EntryFiles;
use crate::errors::ErrorMessage;
use crate::folder::{FolderFile, Kind, answerable_by_git, listed, prefix};
use crate::guarded::start_inside;
use crate::messages::{
    internal, map_folder_ignored, of_git, read_from_files, tool_older, version_unreadable,
};
use crate::output::Output;
use crate::repository::Repository;
use crate::version::stamp::{Stop, stamp};
use crate::version::{MapVersion, readme_version};

/// What a command gets from the run of the tool.
pub struct Run<'r, 'o> {
    /// The current folder.
    pub folder: &'r Path,
    pub env: &'r [(OsString, OsString)],
    /// The version of the tool.
    pub version: &'r str,
    /// True for a release build (11c, "The builds").
    pub release: bool,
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

    /// The `PATH` for the search of a program, with no folder of the
    /// repository (11b, D1082).
    #[must_use]
    pub fn search_path(&self) -> Option<OsString> {
        self.var("PATH")
            .map(|path| ikarita_exec::search_path(path, self.folder))
    }

    /// The warning `read-from-files`, when a reader read the files alone.
    pub fn warn_from_files(&mut self, all: &[FromFiles]) {
        let is_left_out = |command: &str| {
            let path = self.var("PATH");
            path.is_some_and(|path| ikarita_exec::is_left_out(command, path, self.folder))
        };
        let left_out = all
            .first()
            .is_some_and(|first| is_left_out(first.command.as_str()));
        if let Some(warning) = read_from_files(all, left_out) {
            self.output.warning(warning);
        }
    }
}

/// The map of a tree (the working folder, or a tree that the export of
/// 13a wrote), and its map files with the version `stamp` (11c, "The
/// builds"). It has no hash of the contents.
///
/// # Errors
///
/// The error of a reader or of the core.
pub fn map_of_tree(
    code: &CodeTree,
    run: &Run,
    stamp: &str,
) -> Result<(CoreMap, Vec<MapFile>), ErrorMessage> {
    let made = code_map_of_tree(code, run.search_path())?;
    with_texts(code, made, stamp)
}

/// The error of a version of the map that stops the command (11c):
/// `tool-older` or `version-unreadable`.
#[must_use]
pub fn stopped(stop: Stop, tool: &str) -> ErrorMessage {
    match stop {
        Stop::ToolOlder { map } => tool_older(&map, tool),
        Stop::Unreadable { lines } => version_unreadable(&readme_path(), &lines),
    }
}

/// The map of a tree with the hashes of the contents, that the change
/// compares; with the `PATH` of the readers and the version of the tool
/// (the change view makes the map of a commit with no `Run`).
///
/// # Errors
///
/// The error of a reader or of the core.
pub fn map_of_tree_with(
    code: &CodeTree,
    path: Option<OsString>,
    version: &str,
) -> Result<(CoreMap, Vec<MapFile>), ErrorMessage> {
    let made = code_map_with_contents(code, path)?;
    with_texts(code, made, version)
}

/// The map of a tree with the texts of its description files, and its map
/// files.
fn with_texts(
    code: &CodeTree,
    mut made: CoreMap,
    version: &str,
) -> Result<(CoreMap, Vec<MapFile>), ErrorMessage> {
    let (all, _) = EntryFiles::load(&code.tree.root, &code.tree.files)?;
    all.put_into(&mut made, code)?;
    let files = map_files(&made.map, &made.reach, version);
    Ok((made, files))
}

/// The map of the code of a tree, with no text of a description file and no
/// hash of the contents: only the change needs these, and a hash reads each
/// picture and each document of the repository (D971).
///
/// # Errors
///
/// The error of a reader or of the core.
pub fn code_map_of_tree(code: &CodeTree, path: Option<OsString>) -> Result<CoreMap, ErrorMessage> {
    let made = code_map(code, path, None)?;
    // A reader can skip a file that it cannot read: a map without that file
    // is wrong, so it stops the command.
    let files = made.map.parts.iter().flat_map(|part| &part.files);
    code.can_read(files)
        .map_err(|error| ErrorMessage::of_core(&error.into()))?;
    Ok(made)
}

/// `code_map_of_tree` with the hashes of the contents.
///
/// # Errors
///
/// The error of a reader or of the core.
pub fn code_map_with_contents(
    code: &CodeTree,
    path: Option<OsString>,
) -> Result<CoreMap, ErrorMessage> {
    code_map(code, path, Some(code))
}

fn code_map(
    code: &CodeTree,
    path: Option<OsString>,
    contents: Option<&dyn FileBytes>,
) -> Result<CoreMap, ErrorMessage> {
    let tree = &code.tree;
    let runner = LanguageRunner::with_path(&tree.root, path)
        .map(|runner| match crate::parse_child::program() {
            Some(program) => runner
                .with_parse_children(program)
                .with_shelves(Arc::new(code.replies())),
            None => runner,
        })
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
    map_tree(tree, &readers, &runner, contents).map_err(|error| ErrorMessage::of_core(&error))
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

/// "The paths that the tool adds" (11a): `git add` of each map file that the
/// index does not have as it is in the working folder, and
/// `git rm --cached` of each path of the index under the map folder that
/// is not a map file and is not in the working folder (the files of the
/// tool that the run deleted, or that were already absent). A description
/// file is never one of them: the hook puts it into the index by itself. A file that is
/// in the working folder and is not a map file is a foreign file: it stays
/// in the index as it is. `index` is a temporary index of the tool, or
/// none for the index of the environment.
///
/// # Errors
///
/// `git-failed`, or `write-failed` for the temporary file of the paths.
pub fn add_map(
    repository: &Repository,
    index: Option<&Path>,
    files: &[MapFile],
) -> Result<(), ErrorMessage> {
    let git = repository.git();
    let root = &repository.root;
    let pages = files
        .iter()
        .map(|file| format!("{}{}", prefix(), file.path));
    let pages: BTreeSet<String> = pages.collect();
    let staged = git
        .index_paths(root, index, &map_folder())
        .map_err(|error| of_git(&error))?;
    let changed = git
        .unstaged_paths(root, index, &map_folder())
        .map_err(|error| of_git(&error))?;
    let is_same =
        |path: &&String| staged.binary_search(path).is_ok() && changed.binary_search(path).is_err();
    let add: Vec<String> = pages
        .iter()
        .filter(|path| !is_same(path))
        .cloned()
        .collect();
    let remove: Vec<String> = staged
        .into_iter()
        .filter(|path| !pages.contains(path))
        .filter(|path| !path.starts_with(&crate::description_file::folder()))
        .filter(|path| fs::symlink_metadata(root.join(path)).is_err())
        .collect();
    git.add_paths(root, index, &add, &remove)
        .map_err(|error| of_git(&error))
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
    readme_version(&String::from_utf8_lossy(&start_inside(root, &readme)?))
}

/// The version of the committed map when a run of this build raises it:
/// the note `map-older` of `check` and of `open` (11c, D497). A build
/// from source keeps an older version, so for it the map is not older; a
/// newer or unreadable version gives none here (`check` stops on it).
#[must_use]
pub fn older_map(repository: &Repository, run: &Run) -> Option<String> {
    let listed = listed(&repository.root, &repository.paths);
    let version = readme_version_of_tree(&repository.root, &listed);
    stamp(version.as_ref(), run.version, run.release)
        .ok()?
        .raised
}

/// The counts of the parts: all parts, the code parts that need a
/// description (28a, D503), and those with none (07a).
#[must_use]
pub fn part_counts(map: &Map) -> (usize, usize, usize) {
    let code: Vec<_> = map
        .parts
        .iter()
        .filter(|part| part.needs_description())
        .collect();
    let none = code
        .iter()
        .filter(|part| part.description.is_none())
        .count();
    (map.parts.len(), code.len(), none)
}

/// One action of the setup (10d, 11b).
#[derive(Clone, Serialize)]
pub struct SetupAction {
    pub action: &'static str,
    pub path: Option<String>,
    pub done: bool,
}

/// One line of text output: the word in a field of 9 characters, one
/// space, and the path, with the escapes of the characters that cannot
/// be printed (10a, 10b).
#[must_use]
pub fn file_line(word: &str, path: &str) -> String {
    format!("{word} {}\n", crate::shown::shown(path))
}
