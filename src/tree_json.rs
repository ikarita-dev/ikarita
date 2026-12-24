//! The list "Parts" in a snapshot (14a, "The list Parts"; 33a): the entries
//! of the list from what git gives, and the JSON form of its rows.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use ikarita_core::{EntryKind, PartTree, Row, Sign, TreeEntry, map_folder};
use ikarita_git::StatusEntry;
use serde::ser::SerializeSeq;
use serde::{Serialize, Serializer};

/// The entries of the list: each path of `paths` that is on the disk, and
/// each removed file. `changes` are the files that changed since the
/// compared commit, `status` the changes that are not committed. A file of
/// the committed map has no sign: the tool writes it at each commit.
#[must_use]
pub fn tree_entries(
    root: &Path,
    paths: &[String],
    changes: &[(char, String)],
    status: &[StatusEntry],
) -> Vec<TreeEntry> {
    // The files of the working folder that `HEAD` does not have.
    let not_committed: HashSet<&str> = status
        .iter()
        .filter(|entry| matches!(entry.index, b'?' | b'A' | b'R' | b'C') || entry.worktree == b'A')
        .filter_map(|entry| std::str::from_utf8(&entry.path).ok())
        .collect();
    let letters: HashMap<&str, char> = changes
        .iter()
        .map(|(letter, path)| (path.as_str(), *letter))
        .collect();
    let map = format!("{}/", map_folder());
    let sign = |path: &str| {
        if path.starts_with(&map) {
            None
        } else if not_committed.contains(path) {
            Some(Sign::NotCommitted)
        } else {
            letters.get(path).map(|letter| match letter {
                'A' => Sign::New,
                _ => Sign::Changed,
            })
        }
    };
    let mut entries: Vec<TreeEntry> = paths
        .iter()
        .filter_map(|path| {
            let meta = fs::symlink_metadata(root.join(path)).ok()?;
            let kind = if meta.is_dir() {
                EntryKind::Repository
            } else if meta.is_symlink() {
                EntryKind::Link
            } else {
                EntryKind::File
            };
            Some(TreeEntry {
                path: path.clone(),
                kind,
                sign: sign(path),
            })
        })
        .collect();
    let here: HashSet<&str> = entries.iter().map(|entry| entry.path.as_str()).collect();
    let removed: Vec<TreeEntry> = changes
        .iter()
        .filter(|(letter, path)| {
            *letter == 'D' && !here.contains(path.as_str()) && !path.starts_with(&map)
        })
        .map(|(_, path)| TreeEntry {
            path: path.clone(),
            kind: EntryKind::File,
            sign: Some(Sign::Removed),
        })
        .collect();
    entries.extend(removed);
    entries
}

/// `{ words, rows, notCommitted? }` (14a, "The list Parts").
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeData<'a> {
    words: &'a [String],
    rows: Rows<'a>,
    /// Only in a local page: what its button `Share` takes out (D757).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    not_committed: Vec<&'a String>,
}

impl<'a> TreeData<'a> {
    /// The JSON form of the list.
    #[must_use]
    pub fn of(tree: &'a PartTree, local: bool) -> Self {
        TreeData {
            words: &tree.words,
            rows: Rows(&tree.rows),
            not_committed: tree.not_committed.iter().filter(|_| local).collect(),
        }
    }
}

struct Rows<'a>(&'a [Row]);

impl Serialize for Rows<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut list = serializer.serialize_seq(Some(self.0.len()))?;
        for row in self.0 {
            match row {
                Row::Part(at) => list.serialize_element(at)?,
                Row::File(text) => list.serialize_element(text)?,
                Row::Folder(rows) => list.serialize_element(&Rows(rows))?,
            }
        }
        list.end()
    }
}
