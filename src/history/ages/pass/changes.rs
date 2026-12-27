//! What the pass knows of each commit: the changes of the files of the parts
//! against each parent, and their hunks.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use ikarita_git::{Git, GitError, Hunks, PassedCommit, in_calls};

use super::super::hunks::{Hunk, parse_hunks};
use super::super::prepare::{Count, Job};

/// How one commit changes one file against one parent.
#[derive(Clone, Copy)]
pub(super) enum FileChange<'a> {
    Added,
    Hunks(&'a [Hunk]),
    /// Removed, another type of file, binary, or with no hunks here.
    Other,
}

/// The changes of one commit against one parent, or against nothing.
#[derive(Default)]
struct Pair {
    /// The changed files that the parts name: the status and the two blobs.
    files: HashMap<u32, (u8, String, String)>,
    /// A new file can be an old one with another name: only git knows.
    can_rename: bool,
}

pub(super) struct Changes<'a> {
    commits: &'a [PassedCommit],
    by_id: HashMap<&'a str, usize>,
    /// The number of each path that the parts name.
    paths: HashMap<&'a str, u32>,
    copies: bool,
    /// For each commit that is read: one pair for each parent.
    pairs: Vec<Vec<Pair>>,
    hunks: HashMap<(String, String), Option<Vec<Hunk>>>,
}

impl<'a> Changes<'a> {
    pub fn new(commits: &'a [PassedCommit], jobs: &[&'a Job], copies: bool) -> Changes<'a> {
        let mut paths = HashMap::new();
        for job in jobs {
            let files = match &job.count {
                Count::Files(files) => files.as_slice(),
                Count::Span(span) => std::slice::from_ref(&span.path),
            };
            let ranges = job.ranges.iter().map(|range| &range.path);
            for path in ranges.chain(files) {
                let next = u32::try_from(paths.len()).unwrap_or(u32::MAX);
                paths.entry(path.as_str()).or_insert(next);
            }
        }
        let by_id = commits.iter().enumerate();
        Changes {
            commits,
            by_id: by_id.map(|(at, commit)| (commit.id.as_str(), at)).collect(),
            paths,
            copies,
            pairs: Vec::new(),
            hunks: HashMap::new(),
        }
    }

    pub fn commit(&self, at: usize) -> &PassedCommit {
        &self.commits[at]
    }

    /// The place of a commit; none when the pass does not know it.
    pub fn place(&self, id: &str) -> Option<usize> {
        self.by_id.get(id).copied()
    }

    /// True when the changes of the commit are read.
    pub fn is_read(&self, at: usize) -> bool {
        at < self.pairs.len()
    }

    /// Reads the changes of the commits up to `end`, and the hunks of the
    /// changes of the files `open`.
    pub fn read(
        &mut self,
        git: &Git,
        top: &Path,
        end: usize,
        open: &HashSet<&str>,
    ) -> Result<(), GitError> {
        let start = self.pairs.len();
        let mut asked: Vec<(&str, Option<&str>)> = Vec::new();
        let mut places = Vec::new();
        let mut pairs: Vec<Vec<Pair>> = Vec::new();
        for (at, commit) in self.commits[start..end].iter().enumerate() {
            let parents = commit.parents.iter().map(|parent| Some(parent.as_str()));
            let parents: Vec<Option<&str>> = parents.collect();
            let parents = if parents.is_empty() {
                vec![None]
            } else {
                parents
            };
            pairs.push(parents.iter().map(|_| Pair::default()).collect());
            for (nth, parent) in parents.into_iter().enumerate() {
                asked.push((&commit.id, parent));
                places.push((at, nth));
            }
        }
        // The pairs of each open file with hunks.
        let mut changed: HashMap<&str, Vec<usize>> = HashMap::new();
        git.raw_changes(top, &asked, |number, change| {
            let (at, nth) = places[number];
            let pair = &mut pairs[at][nth];
            pair.can_rename |= change.status == b'D' || self.copies && change.status != b'A';
            let Ok(path) = std::str::from_utf8(change.path) else {
                return;
            };
            if let Some((path, name)) = self.paths.get_key_value(path) {
                let file = (change.status, change.old.to_owned(), change.new.to_owned());
                pair.files.insert(*name, file);
                if change.status == b'M' && open.contains(path) {
                    changed.entry(path).or_default().push(number);
                }
            }
            // A literal path of git also names each file in a folder of this
            // name, so a folder that became a file counts.
            for (end, _) in path.match_indices('/') {
                if let Some(name) = self.paths.get(&path[..end]) {
                    let file = (b'D', String::new(), String::new());
                    pair.files.entry(*name).or_insert(file);
                }
            }
        })?;
        let mut paths: Vec<&str> = changed.keys().copied().collect();
        paths.sort_unstable();
        for paths in in_calls(&paths) {
            let numbers = paths.iter().flat_map(|path| &changed[path]);
            let numbers: std::collections::BTreeSet<usize> = numbers.copied().collect();
            let some: Vec<_> = numbers.into_iter().map(|number| asked[number]).collect();
            let found: Hunks = git.blob_hunks(top, &some, &paths)?;
            let found = found.into_iter();
            self.hunks
                .extend(found.map(|(ids, text)| (ids, text.map(|text| parse_hunks(&text)))));
        }
        self.pairs.extend(pairs);
        Ok(())
    }

    /// True when a new file of the pair can be a renamed one.
    pub fn can_rename(&self, at: usize, parent: usize) -> bool {
        self.pairs[at][parent].can_rename
    }

    /// The change of a file; none when the commit does not change it.
    pub fn change(&self, at: usize, parent: usize, path: &str) -> Option<FileChange<'_>> {
        let (status, old, new) = self.pairs[at][parent].files.get(self.paths.get(path)?)?;
        Some(match status {
            b'A' => FileChange::Added,
            // A change of only the mode has no hunk.
            b'M' if old == new => FileChange::Hunks(&[]),
            b'M' => {
                let hunks = self.hunks.get(&(old.clone(), new.clone()));
                let hunks = hunks.and_then(Option::as_deref);
                hunks.map_or(FileChange::Other, FileChange::Hunks)
            }
            _ => FileChange::Other,
        })
    }
}
