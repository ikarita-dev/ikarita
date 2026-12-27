//! The cache of the ages for one `HEAD` (13b, "Keeping open fast"):
//! `<common>/<name>/cache/<tool version>/ages-<HEAD>.json`, with only the
//! committed ages, at most 5 files. After a new commit, the entries of an
//! older `HEAD` that are the same now are used again.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ikarita_git::Git;
use serde::{Deserialize, Serialize};

use super::calls::Found;
use super::prepare::{Count, Job, Range};
use crate::guarded::read_kept;
use crate::history::map_cache::{cache_root, prune, touch, write_renamed};

/// At most this many files of ages, in all version folders.
const MOST: usize = 5;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AgesFile {
    cache: u32,
    tool: String,
    head: String,
    ages: Vec<Entry>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Entry {
    ranges: Vec<RangeJson>,
    files: Option<Vec<String>>,
    span: Option<RangeJson>,
    commit: String,
    time: i64,
    oldest: bool,
    after: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RangeJson {
    path: String,
    first: u32,
    last: u32,
}

fn range_json(range: &Range) -> RangeJson {
    RangeJson {
        path: range.path.clone(),
        first: range.first,
        last: range.last,
    }
}

/// The key of a job: its ranges, its files and its span.
type Key = (Vec<RangeJson>, Option<Vec<String>>, Option<RangeJson>);

fn key(job: &Job) -> Key {
    let ranges = job.ranges.iter().map(range_json).collect();
    match &job.count {
        Count::Files(files) => (ranges, Some(files.clone()), None),
        Count::Span(span) => (ranges, None, Some(range_json(span))),
    }
}

fn ages_path(common: &Path, version: &str, head: &str) -> PathBuf {
    cache_root(common)
        .join(version)
        .join(format!("ages-{head}.json"))
}

/// The kept ages, by the key of their job.
#[derive(Default)]
pub(crate) struct Kept {
    found: HashMap<Key, Found>,
    of_older: bool,
}

impl Kept {
    /// The kept result of a job, when an entry has its key.
    pub(crate) fn find(&self, job: &Job) -> Option<Found> {
        self.found.get(&key(job)).cloned()
    }

    /// True when they come from the file of an older `HEAD`.
    pub(crate) fn is_of_older(&self) -> bool {
        self.of_older
    }

    fn of(entries: Vec<Entry>, of_older: bool) -> Kept {
        let entries = entries.into_iter().map(|entry| {
            let found = Found {
                commit: entry.commit,
                time: entry.time,
                oldest: entry.oldest,
                after: entry.after,
            };
            ((entry.ranges, entry.files, entry.span), found)
        });
        Kept {
            found: entries.collect(),
            of_older,
        }
    }
}

/// The entries of the file of one commit; `None` when it is not valid.
fn read(common: &Path, version: &str, head: &str) -> Option<Vec<Entry>> {
    let bytes = read_kept(&ages_path(common, version, head)).ok()?;
    let file: AgesFile = serde_json::from_slice(&bytes).ok()?;
    let valid = file.cache == 1 && file.tool == version && file.head == head;
    valid.then_some(file.ages)
}

/// The kept ages of `HEAD`; with no valid file, the ones of an older `HEAD`
/// that are the same now.
pub(crate) fn load(git: &Git, top: &Path, common: &Path, version: &str, head: &str) -> Kept {
    if let Some(entries) = read(common, version, head) {
        touch(&ages_path(common, version, head));
        return Kept::of(entries, false);
    }
    older(common, version)
        .iter()
        .find_map(|old| {
            let entries = read(common, version, old)?;
            let changed = git.first_parent_changes(top, old, head).ok()??;
            Some(Kept::of(same_after(entries, &changed), true))
        })
        .unwrap_or_default()
}

/// The entries that are the same at a newer `HEAD` (13b, "The ages of an
/// older `HEAD`"): no commit of its first-parent line since the older one
/// changed a file of the entry, so git finds the same lines and files at the
/// older one. The edge of a shallow clone can move: it is asked again.
fn same_after(mut entries: Vec<Entry>, changed: &HashSet<String>) -> Vec<Entry> {
    entries.retain(|entry| {
        let ranges = entry.ranges.iter().chain(&entry.span);
        let mut paths = ranges
            .map(|range| &range.path)
            .chain(entry.files.iter().flatten());
        !entry.oldest && !paths.any(|path| changed.contains(path))
    });
    entries
}

/// The commits that have a file of ages of this version, the newest file
/// first.
fn older(common: &Path, version: &str) -> Vec<String> {
    let Ok(files) = fs::read_dir(cache_root(common).join(version)) else {
        return Vec::new();
    };
    let mut found: Vec<(SystemTime, String)> = files
        .flatten()
        .filter_map(|file| {
            let name = file.file_name();
            let commit = name
                .to_str()?
                .strip_prefix("ages-")?
                .strip_suffix(".json")?;
            let hex = commit.bytes().all(|byte| byte.is_ascii_hexdigit());
            let time = file.metadata().ok()?.modified().ok()?;
            (hex && commit.len() >= 40).then(|| (time, commit.to_owned()))
        })
        .collect();
    found.sort();
    found.into_iter().rev().map(|(_, commit)| commit).collect()
}

/// Keeps the results of `HEAD`, sorted by their ranges, then deletes the
/// oldest files of ages over the limit. A failure is ignored.
pub(crate) fn save(common: &Path, version: &str, head: &str, results: &[(&Job, &Found)]) {
    let mut ages: Vec<Entry> = results
        .iter()
        .map(|(job, found)| {
            let (ranges, files, span) = key(job);
            Entry {
                ranges,
                files,
                span,
                commit: found.commit.clone(),
                time: found.time,
                oldest: found.oldest,
                after: found.after,
            }
        })
        .collect();
    ages.sort_by(|a, b| a.ranges.cmp(&b.ranges));
    ages.dedup();
    let file = AgesFile {
        cache: 1,
        tool: version.to_owned(),
        head: head.to_owned(),
        ages,
    };
    let Ok(bytes) = serde_json::to_vec(&file) else {
        return;
    };
    write_renamed(&ages_path(common, version, head), &bytes);
    prune(&cache_root(common), MOST, |name| {
        name.starts_with("ages-") && name.ends_with(".json")
    });
}
