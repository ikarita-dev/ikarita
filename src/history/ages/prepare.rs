//! From a part of now to the git calls of its age (13b): the ranges of
//! its description at `HEAD`, checked against the changes that are not
//! committed, and what its count reads (its files, or its span).

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;

use ikarita_git::{Git, StatusEntry};
use ikarita_model::{Part, StableName};

use super::hunks::{Hunk, Mapped, map_range, map_span, parse_hunks, shows_rename};

/// Lines of a file at `HEAD`; the order is by path, then first, then last.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Range {
    pub path: String,
    pub first: u32,
    pub last: u32,
}

/// What the count of a part reads at `HEAD`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Count {
    /// The files of the part and of its description, in byte order.
    Files(Vec<String>),
    /// The span of a module written inside a file.
    Span(Range),
}

/// The git calls of the age of one part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Job {
    pub part: StableName,
    /// The ranges of the description at `HEAD`, in the order of its texts.
    pub ranges: Vec<Range>,
    pub count: Count,
}

/// The age of a part before any call of the history.
pub(crate) enum Prepared {
    NotCommitted,
    Unknown,
    Job(Job),
}

/// What the changes that are not committed do to one file.
#[derive(Clone, Debug)]
enum FileChange {
    /// Not in the list of `git status`.
    Same,
    /// A new file: `A` in the index, or not tracked.
    New,
    /// A changed file, or the new path of a rename: its path at `HEAD`
    /// and its hunks.
    Hunks { head: String, hunks: Vec<Hunk> },
    /// A git call failed.
    Failed,
}

/// The files of now against `HEAD`, each read at most one time.
pub(crate) struct Prepare<'a> {
    git: &'a Git,
    top: &'a Path,
    status: HashMap<&'a [u8], &'a StatusEntry>,
    files: RefCell<HashMap<String, FileChange>>,
}

impl<'a> Prepare<'a> {
    pub(crate) fn new(git: &'a Git, top: &'a Path, status: &'a [StatusEntry]) -> Prepare<'a> {
        Prepare {
            git,
            top,
            status: status
                .iter()
                .map(|entry| (entry.path.as_slice(), entry))
                .collect(),
            files: RefCell::new(HashMap::new()),
        }
    }

    /// The change of one file (13b, the steps 1 to 4).
    fn change(&self, path: &str) -> FileChange {
        if let Some(known) = self.files.borrow().get(path) {
            return known.clone();
        }
        let change = match self.status.get(path.as_bytes()) {
            None => FileChange::Same,
            Some(entry) if entry.index == b'A' || entry.index == b'?' => FileChange::New,
            Some(entry) => match (entry.index, &entry.old) {
                (b'R', Some(old)) => self.renamed(path, old),
                _ => self.changed(path),
            },
        };
        self.files
            .borrow_mut()
            .insert(path.to_owned(), change.clone());
        change
    }

    /// Step 4: `git diff -U0 HEAD -- <path>`.
    fn changed(&self, path: &str) -> FileChange {
        match self.git.diff_head(self.top, &[path], false) {
            Ok(diff) => FileChange::Hunks {
                head: path.to_owned(),
                hunks: parse_hunks(&diff),
            },
            Err(_) => FileChange::Failed,
        }
    }

    /// Step 3: the new path of a rename. When git shows the pair as a
    /// rename, its hunks, with the old path at `HEAD`; else a new file.
    fn renamed(&self, path: &str, old: &[u8]) -> FileChange {
        let Ok(old) = std::str::from_utf8(old) else {
            return FileChange::New;
        };
        match self.git.diff_head(self.top, &[old, path], true) {
            Ok(diff) if shows_rename(&diff) => FileChange::Hunks {
                head: old.to_owned(),
                hunks: parse_hunks(&diff),
            },
            Ok(_) => FileChange::New,
            Err(_) => FileChange::Failed,
        }
    }

    /// The path at `HEAD` of a file of now: none for a new file.
    fn head_path(&self, path: &str) -> Result<Option<String>, ()> {
        match self.change(path) {
            FileChange::Same => Ok(Some(path.to_owned())),
            FileChange::New => Ok(None),
            FileChange::Hunks { head, .. } => Ok(Some(head)),
            FileChange::Failed => Err(()),
        }
    }

    /// The git calls of the age of a part with a description; `None` for
    /// a part with no age (no description, or a data store).
    pub(crate) fn prepare(&self, part: &Part) -> Option<Prepared> {
        let description = part.description.as_ref()?;
        if part.kind.is_data_store() {
            return None;
        }
        let texts = [&description.doc_comment, &description.cargo_description];
        let mut ranges = Vec::new();
        let mut range_files = Vec::new();
        for text in texts.into_iter().flatten() {
            let Some(first) = text.place.line else {
                return Some(Prepared::Unknown);
            };
            let path = text.place.path.as_str();
            range_files.push(path);
            let range = match self.change(path) {
                FileChange::Same => Range {
                    path: path.to_owned(),
                    first,
                    last: text.last_line,
                },
                FileChange::New => return Some(Prepared::NotCommitted),
                FileChange::Failed => return Some(Prepared::Unknown),
                FileChange::Hunks { head, hunks } => {
                    match map_range(&hunks, first, text.last_line) {
                        Some(Mapped::Changed) => return Some(Prepared::NotCommitted),
                        Some(Mapped::At(first, last)) => Range {
                            path: head,
                            first,
                            last,
                        },
                        None => return Some(Prepared::Unknown),
                    }
                }
            };
            ranges.push(range);
        }
        if ranges.is_empty() {
            return None;
        }
        let count = match &part.span {
            Some(span) => self.span(&span.path, span.first_line, span.last_line),
            None => self.files(part.files.iter().map(String::as_str).chain(range_files)),
        };
        Some(count.map_or(Prepared::Unknown, |count| {
            Prepared::Job(Job {
                part: part.name.clone(),
                ranges,
                count,
            })
        }))
    }

    /// The span at `HEAD` of a module written inside a file.
    fn span(&self, path: &str, first: u32, last: u32) -> Option<Count> {
        let (head, hunks) = match self.change(path) {
            FileChange::Same => (path.to_owned(), Vec::new()),
            FileChange::Hunks { head, hunks } => (head, hunks),
            FileChange::New | FileChange::Failed => return None,
        };
        let (first, last) = map_span(&hunks, first, last)?;
        Some(Count::Span(Range {
            path: head,
            first,
            last,
        }))
    }

    /// The files of the count at `HEAD`: a new file does not count, and a
    /// renamed file counts by its old path.
    fn files<'p>(&self, paths: impl Iterator<Item = &'p str>) -> Option<Count> {
        let mut files = Vec::new();
        for path in paths {
            if let Some(head) = self.head_path(path).ok()? {
                files.push(head);
            }
        }
        files.sort();
        files.dedup();
        Some(Count::Files(files))
    }
}
