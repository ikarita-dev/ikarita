//! What git gives for the list "Parts", and its folders in the order of the
//! file list of GitHub (12d, D750).

use std::collections::{BTreeMap, HashSet};

use super::sums::Sum;

/// What is at a path that git gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    File,
    /// A symbolic link.
    Link,
    /// A submodule, or another git repository inside this one.
    Repository,
}

/// The change of a file against the compared point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    New,
    /// New, and not in a commit: its name never leaves the computer.
    NotCommitted,
    Changed,
    Removed,
}

impl Sign {
    /// The sign in the text of a row (14a).
    pub(super) fn text(self) -> &'static str {
        match self {
            Sign::New => "+",
            Sign::NotCommitted => "?",
            Sign::Changed => "~",
            Sign::Removed => "-",
        }
    }
}

/// One path that git gives, from the root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub path: String,
    pub kind: EntryKind,
    pub sign: Option<Sign>,
}

/// One folder of the list. The keys give the order of GitHub, which is the
/// order of git: the bytes of the name, and a folder counts with its `/`.
#[derive(Debug, Default)]
pub(super) struct Folder {
    pub path: String,
    pub folders: BTreeMap<String, Folder>,
    pub files: BTreeMap<String, Entry>,
    pub repository: bool,
    pub sum: Sum,
    pub sign: Option<Sign>,
}

impl Folder {
    pub fn insert(&mut self, mut entry: Entry) {
        let path = entry.path.trim_end_matches('/').to_owned();
        let mut folder = self;
        let mut rest = path.as_str();
        while let Some((name, below)) = rest.split_once('/') {
            folder = folder.child(&format!("{name}/"), name);
            rest = below;
        }
        if entry.kind == EntryKind::Repository {
            let child = folder.child(rest, rest);
            child.repository = true;
            child.sign = entry.sign;
        } else {
            entry.path.clone_from(&path);
            folder.files.insert(rest.to_owned(), entry);
        }
    }

    fn child(&mut self, key: &str, name: &str) -> &mut Folder {
        let path = if self.path.is_empty() {
            name.to_owned()
        } else {
            format!("{}/{name}", self.path)
        };
        self.folders
            .entry(key.to_owned())
            .or_insert_with(|| Folder {
                path,
                ..Folder::default()
            })
    }
}

/// Each folder above a path, and the root folder.
pub(super) fn folders_of(entries: &[Entry]) -> HashSet<&str> {
    let mut here = HashSet::from(["."]);
    for entry in entries {
        let mut path = entry.path.as_str();
        while let Some((folder, _)) = path.rsplit_once('/') {
            if !here.insert(folder) {
                break;
            }
            path = folder;
        }
    }
    here
}
