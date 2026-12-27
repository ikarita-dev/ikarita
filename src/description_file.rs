//! The description files of `docs/<name>/descriptions/` (29a, D513): descriptions of parts outside the code files, with who wrote each text, when, and for which code. This module reads and writes them, finds the entry of a part, and moves an entry with its part.

mod conflict;
mod edit;
mod format;
mod keep;
mod moves;
mod part;
mod renew;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use ikarita_core::{CoreMap, DESCRIPTIONS, Entry, entry_files, map_folder, put_entries};
use ikarita_model::Map;

use crate::code_tree::CodeTree;
use crate::comment_reader::TreeComments;
use crate::errors::ErrorMessage;
use crate::folder::{Kind, is_git_name, kind};
use crate::guarded::read_inside;
use crate::messages::{Notice, descriptions_bad, write_failed};
use crate::place::Place;
use crate::setup::safe_write::write_file;

pub use edit::{Moment, Working, person};
pub use format::{DescriptionFile, FileEntry, HEADER, by_rule};
pub use keep::{Kept, keep, keep_commit, warn_orphans};
pub use moves::{Gone, Head, Moved, Now, is_partly, partly_read, settle};
pub use part::{NotFound, argument_of, find, label_of};

/// The folder of the description files, from the root, with a final `/`.
#[must_use]
pub fn folder() -> String {
    format!("{}/{DESCRIPTIONS}/", map_folder())
}

/// The description files of a tree, by path from the root.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EntryFiles {
    pub files: BTreeMap<String, DescriptionFile>,
}

/// The home of the entry of each part of a map: its description file, from
/// the root, and the words for the first line of that file.
pub struct Homes(BTreeMap<String, (String, String)>);

impl Homes {
    /// The homes of the parts of a map.
    #[must_use]
    pub fn of(map: &Map) -> Homes {
        let labels: BTreeMap<&str, &str> = map
            .parts
            .iter()
            .filter(|part| part.parent.is_none())
            .map(|part| (part.name.as_str(), part.label.as_str()))
            .collect();
        Homes(
            entry_files(map)
                .into_iter()
                .map(|(part, (app, file))| {
                    let title = match app
                        .as_ref()
                        .map(|app| labels.get(app.as_str()).copied().unwrap_or("."))
                    {
                        None => "this repository with no App".to_owned(),
                        Some(".") => "this repository".to_owned(),
                        Some(label) => crate::shown::shown(label),
                    };
                    let path = format!("{}/{file}", map_folder());
                    (part.as_str().to_owned(), (path, title))
                })
                .collect(),
        )
    }

    /// The description file of a part of the map.
    #[must_use]
    pub fn file(&self, part: &str) -> Option<&str> {
        self.0.get(part).map(|(file, _)| file.as_str())
    }
}

impl EntryFiles {
    /// Reads the description files among the paths (from the root) of a
    /// tree, with a note for each key that this version does not know.
    ///
    /// # Errors
    ///
    /// `descriptions-bad` for a file that breaks a rule, with its line.
    pub fn load(root: &Path, paths: &[String]) -> Result<(Self, Vec<Notice>), ErrorMessage> {
        let start = folder();
        let mut all = EntryFiles::default();
        let mut notes = Vec::new();
        for path in paths.iter().filter(|path| path.starts_with(&start)) {
            if kind(root, path) != Some(Kind::Descriptions) {
                continue;
            }
            let bytes = read_inside(root, path).map_err(|error| {
                descriptions_bad(path, None, &format!("cannot read it: {error}"))
            })?;
            let (file, more) = DescriptionFile::parse(path, &bytes)?;
            all.files.insert(path.clone(), file);
            notes.extend(more);
        }
        Ok((all, notes))
    }

    /// The files of `load`, and the files of the disk that git ignores: the
    /// texts of this computer only (29a, D593). For what a person sees on
    /// this computer, never for the committed map.
    ///
    /// # Errors
    ///
    /// `descriptions-bad`.
    pub fn load_all(root: &Path, paths: &[String]) -> Result<(Self, Vec<Notice>), ErrorMessage> {
        let (mut all, mut notes) = EntryFiles::load(root, paths)?;
        let (local, more) = EntryFiles::load_ignored(root, paths)?;
        all.files.extend(local.files);
        notes.extend(more);
        Ok((all, notes))
    }

    /// The files of the disk in the folder that are not in `paths` (the
    /// files that git tracks and that it does not ignore): git ignores
    /// them.
    ///
    /// # Errors
    ///
    /// `descriptions-bad`.
    pub fn load_ignored(
        root: &Path,
        paths: &[String],
    ) -> Result<(Self, Vec<Notice>), ErrorMessage> {
        let mut found = Vec::new();
        let mut folders = vec![folder().trim_end_matches('/').to_owned()];
        while let Some(at) = folders.pop() {
            for entry in fs::read_dir(root.join(&at)).into_iter().flatten().flatten() {
                let Ok(name) = entry.file_name().into_string() else {
                    continue;
                };
                let path = format!("{at}/{name}");
                match entry.file_type() {
                    Ok(kind) if kind.is_dir() && !is_git_name(&name) => folders.push(path),
                    Ok(kind) if kind.is_file() && paths.binary_search(&path).is_err() => {
                        found.push(path);
                    }
                    _ => {}
                }
            }
        }
        EntryFiles::load(root, &found)
    }

    /// The entry of a part, with its file: the one of the home of the part
    /// when two files have one, else the first in byte order.
    #[must_use]
    pub fn entry(&self, part: &str, homes: &Homes) -> Option<(&str, &FileEntry)> {
        let home = homes.file(part);
        home.and_then(|home| self.files.get_key_value(home))
            .into_iter()
            .chain(&self.files)
            .find_map(|(path, file)| Some((path.as_str(), file.entries.get(part)?)))
    }

    /// Each stable name that has an entry.
    #[must_use]
    pub fn names(&self) -> BTreeSet<&str> {
        self.files
            .values()
            .flat_map(|file| file.entries.keys().map(String::as_str))
            .collect()
    }

    /// Puts the entry of a part into its home, and removes it from each
    /// other file. A part with no home changes nothing.
    pub fn set(&mut self, part: &str, entry: FileEntry, homes: &Homes) {
        let Some((home, title)) = homes.0.get(part) else {
            return;
        };
        self.remove(part);
        let file = self.files.entry(home.clone()).or_default();
        file.title.clone_from(title);
        file.entries.insert(part.to_owned(), entry);
    }

    /// Removes the entry of a stable name. A file with no entry goes.
    pub fn remove(&mut self, part: &str) -> Option<FileEntry> {
        let mut removed = None;
        for file in self.files.values_mut() {
            if let Some(entry) = file.entries.remove(part) {
                removed = Some(entry);
            }
        }
        self.files.retain(|_, file| !file.entries.is_empty());
        removed
    }

    /// The names of the entries that are no part of the map, with their
    /// file.
    #[must_use]
    pub fn orphans(&self, map: &Map) -> Vec<(String, String)> {
        let parts: BTreeSet<&str> = map.parts.iter().map(|part| part.name.as_str()).collect();
        self.files
            .iter()
            .flat_map(|(path, file)| file.entries.keys().map(move |name| (name, path)))
            .filter(|(name, _)| !parts.contains(name.as_str()))
            .map(|(name, path)| (name.clone(), path.clone()))
            .collect()
    }

    /// Puts the entries into the map (29a, "The order of the sources").
    /// `root` is the folder of the tree of the map.
    ///
    /// # Errors
    ///
    /// `read-failed` for a file of a part with an entry.
    pub fn put_into(&self, core: &mut CoreMap, code: &CodeTree) -> Result<(), ErrorMessage> {
        let described = core.map.parts.iter().any(|part| {
            part.description
                .as_ref()
                .is_some_and(|text| text.description_file.is_some())
        });
        if self.files.is_empty() && !described {
            return Ok(());
        }
        let homes = Homes::of(&core.map);
        let entries: BTreeMap<&str, &Entry> = self
            .names()
            .into_iter()
            .filter_map(|name| Some((name, &self.entry(name, &homes)?.1.entry)))
            .collect();
        put_entries(
            core,
            &entries,
            code,
            &TreeComments::new(&code.tree.root, &code.replies()),
        )
        .map_err(|error| ErrorMessage::of_core(&error))
    }

    /// The bytes of each file that differs from `old`: `None` for a file
    /// that goes.
    #[must_use]
    pub fn changes(&self, old: &EntryFiles) -> Vec<(String, Option<String>)> {
        let paths: BTreeSet<&String> = self.files.keys().chain(old.files.keys()).collect();
        paths
            .into_iter()
            .filter_map(|path| {
                let text = |all: &EntryFiles| all.files.get(path).map(DescriptionFile::text);
                let (new, old) = (text(self), text(old));
                (new != old).then(|| (path.clone(), new))
            })
            .collect()
    }
}

/// Writes the changes of `EntryFiles::changes` into the folder of the
/// repository: each file by a temporary file and a rename (23b, rule 6).
///
/// # Errors
///
/// `write-failed`.
pub fn write_changes(
    root: &Path,
    changes: &[(String, Option<String>)],
) -> Result<(), ErrorMessage> {
    for (path, text) in changes {
        let done = match text {
            Some(text) => write_file(root, path, text.as_bytes(), 0o644),
            None => Place::open(root, path)
                .and_then(|place| place.is_for_a_file().and_then(|()| place.remove()))
                .or_else(|error| match error.kind() {
                    io::ErrorKind::NotFound => Ok(()),
                    _ => Err(error),
                }),
        };
        done.map_err(|error| write_failed(path, &error))?;
        if text.is_none() {
            // Only an empty folder goes: another removal fails.
            let mut folder = Path::new(path).parent();
            while let Some(at) = folder.filter(|at| at.starts_with(folder_path())) {
                let removed = Place::open(root, &at.to_string_lossy())
                    .and_then(|folder| folder.remove_folder());
                if removed.is_err() {
                    break;
                }
                folder = at.parent();
            }
        }
    }
    Ok(())
}

/// The folder of the description files as a path.
fn folder_path() -> std::path::PathBuf {
    Path::new(&map_folder()).join(DESCRIPTIONS)
}
