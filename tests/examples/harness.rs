//! The comparison of an example repository with its expected files (03b,
//! "How the test compares"; 16b): the tree with no git, two runs with the
//! same bytes, the expected files that exist, and no change in `repo/`.
//! With the update, it writes each result over its expected file.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ikarita_core::map_tree;
use ikarita_model::{CommandRunner, Reader, Tree};

use crate::errors::ErrorMessage;

/// The expected file of the map data.
const MAP: &str = "map.json";
/// The expected file of the message of an example that must stop.
const ERROR: &str = "error.txt";

/// What one run gives: the JSON of the map data, or the message of the
/// error on standard error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Map(String),
    Error(String),
}

/// The readers and the runner of the runs, and whether the test writes
/// each result over its expected file.
pub struct Run<'a> {
    pub readers: &'a [&'a dyn Reader],
    pub runner: &'a dyn CommandRunner,
    pub update: bool,
}

/// Compares each example of the folder, in byte order of name. Gives one
/// text for each example that fails. A folder that does not exist has no
/// example.
pub fn check_folder(folder: &Path, run: &Run) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut examples: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    examples.sort();
    examples
        .iter()
        .filter_map(|example| check_example(example, run).err())
        .collect()
}

/// Compares one example: `<example>/repo/` and `<example>/expected/`.
///
/// # Errors
///
/// A text that names the example and the first file that is different,
/// with the different lines.
pub fn check_example(example: &Path, run: &Run) -> Result<(), String> {
    let name = example
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let fail = |text: String| format!("example {name}: {text}");
    let repo = example.join("repo");
    let before = snapshot(&repo).map_err(|error| fail(format!("repo/ cannot be read: {error}")))?;
    let tree = tree_of(&repo, &before);
    let first = outcome(&tree, run);
    let second = outcome(&tree, run);
    let after = snapshot(&repo).map_err(|error| fail(format!("repo/ cannot be read: {error}")))?;
    if before != after {
        return Err(fail("a file in repo/ changed during the runs".to_owned()));
    }
    if first != second {
        return Err(fail("the second run gave different bytes".to_owned()));
    }
    let expected = example.join("expected");
    let (file, other, bytes) = match &first {
        Outcome::Map(json) => (MAP, ERROR, json),
        Outcome::Error(message) => (ERROR, MAP, message),
    };
    if expected.join(other).exists() {
        return Err(fail(match &first {
            Outcome::Map(_) => format!("expected/{ERROR} exists, but the run made a map"),
            Outcome::Error(message) => {
                format!("expected/{MAP} exists, but the run stopped with:\n{message}")
            }
        }));
    }
    let path = expected.join(file);
    match fs::read_to_string(&path) {
        Ok(text) if text == *bytes => Ok(()),
        Ok(_) | Err(_) if run.update => write(&path, bytes).map_err(fail),
        Ok(text) => Err(fail(format!(
            "expected/{file} is different:\n{}",
            difference(&text, bytes)
        ))),
        Err(_) => match &first {
            // A missing expected file is not compared (03b).
            Outcome::Map(_) => Ok(()),
            Outcome::Error(message) => Err(fail(format!(
                "the run stopped, and expected/{ERROR} does not exist:\n{message}"
            ))),
        },
    }
}

fn write(path: &Path, bytes: &str) -> Result<(), String> {
    let written = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(path, bytes));
    written.map_err(|error| format!("{} cannot be written: {error}", path.display()))
}

/// The result of one run of the readers and the core, as `map` gives it.
fn outcome(tree: &Tree, run: &Run) -> Outcome {
    match map_tree(tree, run.readers, run.runner) {
        Ok(made) => Outcome::Map(made.map.to_json()),
        Err(error) => Outcome::Error(ErrorMessage::of_core(&error).standard_error()),
    }
}

/// The tree of an example: the root is `repo/`, and the files are all its
/// regular files, in byte order (03b).
fn tree_of(repo: &Path, files: &BTreeMap<String, Vec<u8>>) -> Tree {
    Tree {
        root: repo.to_path_buf(),
        files: files.keys().cloned().collect(),
    }
}

/// Each regular file under the folder, by its path from the folder with
/// `/`, with its bytes. A symbolic link is not a regular file.
fn snapshot(folder: &Path) -> io::Result<BTreeMap<String, Vec<u8>>> {
    let mut files = BTreeMap::new();
    let mut folders = vec![(folder.to_path_buf(), String::new())];
    while let Some((path, prefix)) = folders.pop() {
        for entry in fs::read_dir(&path)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let relative = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            let kind = entry.file_type()?;
            if kind.is_dir() {
                folders.push((entry.path(), relative));
            } else if kind.is_file() {
                files.insert(relative, fs::read(entry.path())?);
            }
        }
    }
    Ok(files)
}

/// The lines that are different, with their numbers: `-` for the
/// expected line, `+` for the line of the result. At most 20 pairs.
pub fn difference(expected: &str, actual: &str) -> String {
    let expected: Vec<&str> = expected.split('\n').collect();
    let actual: Vec<&str> = actual.split('\n').collect();
    let mut text = String::new();
    let mut shown = 0;
    for at in 0..expected.len().max(actual.len()) {
        let (old, new) = (expected.get(at), actual.get(at));
        if old == new {
            continue;
        }
        if shown == 20 {
            text.push_str("…\n");
            break;
        }
        shown += 1;
        let line = at + 1;
        if let Some(old) = old {
            text.push_str(&format!("{line} - {old}\n"));
        }
        if let Some(new) = new {
            text.push_str(&format!("{line} + {new}\n"));
        }
    }
    text
}

// This file is loaded with a path, so its module folder is its own folder.
#[cfg(test)]
#[path = "harness/tests.rs"]
mod tests;
