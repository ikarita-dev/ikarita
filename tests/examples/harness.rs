//! The comparison of an example repository with its expected files (03b,
//! "How the test compares"; 16b): the tree with no git, two runs with the
//! same bytes, the expected files that exist, and no change in `repo/`.
//! The runs use a copy of `repo/` outside the repository of ikarita.
//! With the update, it writes each result over its expected file.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use ikarita_core::{CoreMap, map_tree};
use ikarita_exec::LanguageRunner;
use ikarita_model::{CommandRunner, Reader, Tree};

use ikarita::errors::ErrorMessage;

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

/// Which expected files the test writes (03b).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Update {
    /// Compare only.
    No,
    /// `=1`: write each result over its expected file that exists, also
    /// when the result changes from a map to an error or back.
    Existing,
    /// `=new`: as `Existing`, and also write the expected files that do
    /// not exist yet.
    New,
}

impl Update {
    /// The mode of the value of `IKARITA_UPDATE_EXAMPLES`.
    pub fn from_variable(value: Option<&str>) -> Self {
        match value {
            Some("1") => Update::Existing,
            Some("new") => Update::New,
            _ => Update::No,
        }
    }
}

/// The readers of the runs, and the update mode. The command runner is
/// the one of the tool: `LanguageRunner` of `ikarita-exec`, for the tree
/// of each example.
pub struct Run<'a> {
    pub readers: &'a [&'a dyn Reader],
    pub update: Update,
}

/// Compares each example of the folder, in byte order of name. Gives one
/// text for each example that fails. A folder that does not exist has no
/// example yet (a note); a folder that exists must hold an example.
pub fn check_folder(folder: &Path, run: &Run) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        eprintln!(
            "note: {} does not exist, so no example ran",
            folder.display()
        );
        return Vec::new();
    };
    let mut examples: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    examples.sort();
    if examples.is_empty() {
        return vec![format!("{} exists and has no example", folder.display())];
    }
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
    let repo = std::path::absolute(example.join("repo"))
        .map_err(|error| fail(format!("repo/ has no absolute path: {error}")))?;
    let before = snapshot(&repo).map_err(|error| fail(format!("repo/ cannot be read: {error}")))?;
    let copy =
        RepoCopy::of(&before).map_err(|error| fail(format!("repo/ cannot be copied: {error}")))?;
    let tree = &copy.tree;
    let runner = LanguageRunner::new(&tree.root)
        .map_err(|error| fail(format!("no command runner for repo/: {error:?}")))?;
    let (first, made) = outcome(tree, run.readers, &runner);
    let (second, made_again) = outcome(tree, run.readers, &runner);
    let after = snapshot(&tree.root)
        .map_err(|error| fail(format!("the copy of repo/ cannot be read: {error}")))?;
    let original =
        snapshot(&repo).map_err(|error| fail(format!("repo/ cannot be read: {error}")))?;
    if before != after || before != original {
        return Err(fail("a file in repo/ changed during the runs".to_owned()));
    }
    if first != second || made != made_again {
        return Err(fail("the second run gave different bytes".to_owned()));
    }
    let expected = example.join("expected");
    check_map(&expected, &first, run.update).map_err(fail)?;
    match made {
        Some(made) => super::extra::check_extras(example, &made, run).map_err(fail),
        None => Ok(()),
    }
}

/// Compares the map data or the error with `map.json` or `error.txt`.
fn check_map(expected: &Path, first: &Outcome, update: Update) -> Result<(), String> {
    let (file, other, bytes) = match first {
        Outcome::Map(json) => (MAP, ERROR, json),
        Outcome::Error(message) => (ERROR, MAP, message),
    };
    let path = expected.join(file);
    let other_path = expected.join(other);
    let current = fs::read_to_string(&path).ok();
    if update != Update::No && (current.is_some() || other_path.exists()) {
        // The result changed from a map to an error or back: the other
        // expected file goes, and the new one is written.
        if other_path.exists() {
            fs::remove_file(&other_path).map_err(|error| error.to_string())?;
        }
        return if current
            .as_deref()
            .is_some_and(|text| same_result(file, text, bytes))
        {
            Ok(())
        } else {
            write(&path, bytes)
        };
    }
    if other_path.exists() {
        return Err(match first {
            Outcome::Map(_) => format!("expected/{ERROR} exists, but the run made a map"),
            Outcome::Error(message) => {
                format!("expected/{MAP} exists, but the run stopped with:\n{message}")
            }
        });
    }
    match current {
        Some(text) if same_result(file, &text, bytes) => Ok(()),
        Some(text) => Err(format!(
            "expected/{file} is different:\n{}",
            difference(&text, bytes)
        )),
        None if update == Update::New => write(&path, bytes),
        None => match first {
            // A missing expected file is not compared (03b).
            Outcome::Map(_) => Ok(()),
            Outcome::Error(message) => Err(format!(
                "the run stopped, and expected/{ERROR} does not exist:\n{message}"
            )),
        },
    }
}

/// True when the result is the same as the expected file. A map is the
/// same byte for byte. A message of `error.txt` (03b) is the same when the
/// lines that ikarita writes are the same, and when the result has a
/// detail line if the expected file has one: the text of the detail lines
/// (two spaces at the start) comes from `cargo` or `go`, so it is not
/// compared.
pub fn same_result(file: &str, expected: &str, actual: &str) -> bool {
    if file != ERROR {
        return expected == actual;
    }
    let own = |text: &str| -> (Vec<String>, bool) {
        let lines: Vec<&str> = text.split_inclusive('\n').collect();
        let details = lines.iter().any(|line| line.starts_with("  "));
        let own = lines
            .iter()
            .filter(|line| !line.starts_with("  "))
            .map(|line| (*line).to_owned())
            .collect();
        (own, details)
    };
    let (expected_lines, expected_details) = own(expected);
    let (actual_lines, actual_details) = own(actual);
    expected_lines == actual_lines && (actual_details || !expected_details)
}

pub fn write(path: &Path, bytes: &str) -> Result<(), String> {
    let written = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(path, bytes));
    written.map_err(|error| format!("{} cannot be written: {error}", path.display()))
}

/// The result of one run of the readers and the core, as `map` gives it,
/// and the map that it made.
fn outcome(
    tree: &Tree,
    readers: &[&dyn Reader],
    runner: &dyn CommandRunner,
) -> (Outcome, Option<CoreMap>) {
    match map_tree(tree, readers, runner) {
        Ok(made) => (Outcome::Map(made.map.to_json()), Some(made)),
        Err(error) => (
            Outcome::Error(ErrorMessage::of_core(&error).standard_error()),
            None,
        ),
    }
}

/// The map of the folder `repo/` of an example, made in a copy of it.
///
/// # Errors
///
/// A text when the folder cannot be read or the map cannot be made.
pub fn map_of(repo: &Path, readers: &[&dyn Reader]) -> Result<CoreMap, String> {
    let copy = tree_of_folder(repo).map_err(|error| error.to_string())?;
    let runner = LanguageRunner::new(&copy.tree.root).map_err(|error| format!("{error:?}"))?;
    map_tree(&copy.tree, readers, &runner).map_err(|error| error.to_string())
}

/// The tree of a copy of a folder, as the test makes it for `repo/` of
/// an example.
///
/// # Errors
///
/// The error of a folder that cannot be read or copied.
pub fn tree_of_folder(repo: &Path) -> io::Result<RepoCopy> {
    RepoCopy::of(&snapshot(repo)?)
}

/// A copy of the files of `repo/` of an example in a new folder of the
/// temporary folder of the system, outside any Cargo or Go project, so
/// that an outer `Cargo.toml` or `go.work` never changes the result
/// (03b). The tree of the copy: its root, and all its regular files in
/// byte order. The copy is removed at the end.
pub struct RepoCopy {
    pub tree: Tree,
}

impl RepoCopy {
    /// Writes the files in a new folder.
    ///
    /// # Errors
    ///
    /// The error of a file that cannot be written.
    pub fn of(files: &BTreeMap<String, Vec<u8>>) -> io::Result<Self> {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let folder = std::env::temp_dir().join(format!(
            "example-copy-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::SeqCst)
        ));
        let root = folder.join("repo");
        // The copy owns the folder from here, so it goes also on an error.
        let copy = RepoCopy {
            tree: Tree {
                root: root.clone(),
                files: files.keys().cloned().collect(),
            },
        };
        fs::create_dir_all(&root)?;
        for (path, bytes) in files {
            let target = root.join(path);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(target, bytes)?;
        }
        Ok(copy)
    }
}

impl Drop for RepoCopy {
    fn drop(&mut self) {
        if let Some(folder) = self.tree.root.parent() {
            let _ = fs::remove_dir_all(folder);
        }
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

#[cfg(test)]
mod tests;
