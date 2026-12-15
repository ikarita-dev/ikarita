//! The cache of the ages for one `HEAD` (13b, "Keeping open fast"):
//! `<common>/<name>/cache/<tool version>/ages-<HEAD>.json`, with only the
//! committed ages, at most 5 files.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::calls::Found;
use super::prepare::{Count, Job, Range};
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

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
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
fn key(job: &Job) -> (Vec<RangeJson>, Option<Vec<String>>, Option<RangeJson>) {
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

/// The kept entries of `HEAD`; none when the file is not valid.
pub(crate) fn load(common: &Path, version: &str, head: &str) -> Vec<Entry> {
    let path = ages_path(common, version, head);
    let Some(file) = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<AgesFile>(&bytes).ok())
    else {
        return Vec::new();
    };
    if file.cache != 1 || file.tool != version || file.head != head {
        return Vec::new();
    }
    touch(&path);
    file.ages
}

/// The kept result of a job, when an entry has its key.
pub(crate) fn find(entries: &[Entry], job: &Job) -> Option<Found> {
    let (ranges, files, span) = key(job);
    entries
        .iter()
        .find(|entry| entry.ranges == ranges && entry.files == files && entry.span == span)
        .map(|entry| Found {
            commit: entry.commit.clone(),
            time: entry.time,
            oldest: entry.oldest,
            after: entry.after,
        })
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
