//! The change of one entry in the working folder (29b, "The command"; 29c, "Save"): the map of the working folder, the hash of the code, the writer and the time, and the write of the one file.

use std::ffi::OsString;
use std::path::Path;

use ikarita_core::{CoreMap, Entry, code_hashes};
use ikarita_git::Git;
use ikarita_model::Part;

use super::format::by_rule;
use super::{EntryFiles, FileEntry, Homes, write_changes};
use crate::code_tree::CodeTree;
use crate::commands::code_map_of_tree;
use crate::comment_reader::TreeComments;
use crate::errors::ErrorMessage;
use crate::history::time::offset_time;
use crate::messages::{Notice, of_git};
use crate::repository::Repository;

/// The map of the code of the working folder with its description files.
pub struct Working<'r> {
    pub repository: &'r Repository,
    /// The map of the code, with no text of a description file.
    pub made: CoreMap,
    pub all: EntryFiles,
    /// The notes of the keys that this version does not know.
    pub notes: Vec<Notice>,
    old: EntryFiles,
    /// The working folder when the map was made.
    pub code: CodeTree<'r>,
}

impl<'r> Working<'r> {
    /// Reads the working folder. `path` is the `PATH` of the readers.
    ///
    /// # Errors
    ///
    /// `descriptions-bad`, and the error of a reader or of the core.
    pub fn read(
        repository: &'r Repository,
        path: Option<OsString>,
    ) -> Result<Working<'r>, ErrorMessage> {
        let code = CodeTree::working(repository);
        let (all, notes) = EntryFiles::load_all(&repository.root, &repository.paths)?;
        Ok(Working {
            repository,
            made: code_map_of_tree(&code, path)?,
            code,
            old: all.clone(),
            all,
            notes,
        })
    }

    /// The hash of the code of each of the parts now.
    ///
    /// # Errors
    ///
    /// `read-failed`.
    pub fn hashes(&self, parts: &[&Part]) -> Result<Vec<String>, ErrorMessage> {
        let comments = TreeComments::new(&self.repository.root, &self.code.replies());
        code_hashes(&self.made.map, parts, &self.code, &comments)
            .map_err(|error| ErrorMessage::of_core(&error))
    }

    /// Puts a text into the entry of a part, with its writer, the time, the
    /// commit and `code`, the hash of its code now. False when the entry already has this
    /// text for this code: then nothing changes.
    pub fn put(
        &mut self,
        part: &Part,
        text: &str,
        code: String,
        (by, when): (&str, &Moment),
    ) -> bool {
        let homes = Homes::of(&self.made.map);
        let name = part.name.as_str();
        let old = self.all.entry(name, &homes).map(|(_, entry)| entry.clone());
        if old.as_ref().is_some_and(|old| {
            old.entry.text == text && old.entry.code.as_deref() == Some(code.as_str())
        }) {
            return false;
        }
        let entry = FileEntry {
            entry: Entry {
                text: text.to_owned(),
                by: Some(by.to_owned()),
                at: Some(when.at.clone()),
                commit: when.commit.clone(),
                code: Some(code),
            },
            unknown: old.map(|old| old.unknown).unwrap_or_default(),
        };
        self.all.set(name, entry, &homes);
        true
    }

    /// Each file that changed since the read, and its new text.
    #[must_use]
    pub fn changes(&self) -> Vec<(String, Option<String>)> {
        self.all.changes(&self.old)
    }

    /// Writes the files that changed.
    ///
    /// # Errors
    ///
    /// `write-failed`.
    pub fn write(&self) -> Result<(), ErrorMessage> {
        write_changes(&self.repository.root, &self.changes())
    }
}

/// When a text was written (29a, `at` and `commit`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moment {
    /// RFC 3339, to the second, with the offset of the clock of the writer.
    pub at: String,
    /// The full hash of `HEAD`; none in a repository with no commit.
    pub commit: Option<String>,
}

impl Moment {
    /// The moment now.
    ///
    /// # Errors
    ///
    /// `git-failed`.
    pub fn now(git: &Git, root: &Path) -> Result<Moment, ErrorMessage> {
        let (time, offset) = git.clock(root).map_err(|error| of_git(&error))?;
        Ok(Moment {
            at: offset_time(time, &offset),
            commit: git
                .commit_of(root, "HEAD")
                .map_err(|error| of_git(&error))?,
        })
    }
}

/// The person at the computer (29a, `by`): `human:<user.name of git>`, or
/// `human` when git has no name or the name holds an e-mail address: the
/// tool never writes one.
#[must_use]
pub fn person(git: &Git, root: &Path) -> String {
    git.config_get(root, "user.name", false)
        .ok()
        .flatten()
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty() && !name.contains('@'))
        .map(|name| format!("human:{name}"))
        .filter(|by| by_rule(by).is_none())
        .unwrap_or_else(|| "human".to_owned())
}
