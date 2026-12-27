//! The cache of the map of a commit (13a, "The cache"):
//! `<common>/<name>/cache/<tool version>/<commit>.json`, read only when it
//! is valid and of this version, written with a rename, at most 50 files.

use std::collections::BTreeMap;
use std::time::SystemTime;

use ikarita_core::{FileHash, PartContent, TreeFacts};
use ikarita_model::{FORMAT, Map, StableName, Unread};
use serde::{Deserialize, Serialize};

use super::kept::{Kept, KeptFiles};
use super::looks::is_full_commit;
use super::old_map::OldMap;

/// The version of the form of a cache file: 2 since the folders of the
/// parts (12d), 3 since the blob of the files that no reader reads (D971),
/// 4 since the files that a reader could not read (D985).
const CACHE: u32 = 5;

/// At most this many maps of commits, in all version folders.
const MOST: usize = 50;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CacheFile {
    cache: u32,
    tool: String,
    commit: String,
    map: Map,
    content: Vec<ContentJson>,
    folders: BTreeMap<StableName, String>,
    unread: Vec<Unread>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ContentJson {
    part: StableName,
    files: Vec<FileJson>,
    span: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileJson {
    path: String,
    sha256: String,
}

fn cache_file<'a>(kept: &'a KeptFiles, version: &str, commit: &str) -> Kept<'a> {
    kept.file(&format!("cache/{version}/{commit}.json"))
}

/// True when this user kept a map of the commit.
pub(super) fn is_kept(kept: &KeptFiles, version: &str, commit: &str) -> bool {
    cache_file(kept, version, commit).read().is_ok()
}

/// The kept map of the commit, when its file is valid; the read sets the
/// modification time of the file to now.
pub(super) fn read(kept: &KeptFiles, version: &str, commit: &str) -> Option<OldMap> {
    let kept = cache_file(kept, version, commit);
    let file: CacheFile = serde_json::from_slice(&kept.read().ok()?).ok()?;
    if file.cache != CACHE || file.tool != version || file.commit != commit {
        return None;
    }
    // A build from source can have the version of an older format (02c).
    if file.map.format != FORMAT {
        return None;
    }
    kept.touch();
    let contents = file
        .content
        .into_iter()
        .map(|content| PartContent {
            part: content.part,
            files: content
                .files
                .into_iter()
                .map(|file| FileHash {
                    path: file.path,
                    sha256: file.sha256,
                })
                .collect(),
            span: content.span,
        })
        .collect();
    Some(OldMap {
        map: file.map,
        contents,
        tree: TreeFacts {
            folders: file.folders,
            reasons: BTreeMap::new(),
            urls: BTreeMap::new(),
        },
        unread: file.unread,
    })
}

/// Keeps the map of the commit, then deletes the oldest maps over the
/// limit. A failure is ignored: the cache never stops a command.
pub(super) fn write(kept: &KeptFiles, version: &str, commit: &str, old: &OldMap) {
    let file = CacheFile {
        cache: CACHE,
        tool: version.to_owned(),
        commit: commit.to_owned(),
        map: old.map.clone(),
        content: old
            .contents
            .iter()
            .map(|content| ContentJson {
                part: content.part.clone(),
                files: content
                    .files
                    .iter()
                    .map(|file| FileJson {
                        path: file.path.clone(),
                        sha256: file.sha256.clone(),
                    })
                    .collect(),
                span: content.span.clone(),
            })
            .collect(),
        folders: old.tree.folders.clone(),
        unread: old.unread.clone(),
    };
    let Ok(bytes) = serde_json::to_vec(&file) else {
        return;
    };
    let _ = cache_file(kept, version, commit).write(&bytes, false);
    prune(kept, MOST, |name| {
        name.strip_suffix(".json").is_some_and(is_full_commit)
    });
}

/// Deletes the oldest files (by modification time) whose name `counts`,
/// in all version folders of the cache, until at most `most` stay; then
/// deletes each empty version folder. It never enters a linked folder.
pub(super) fn prune(kept: &KeptFiles, most: usize, counts: impl Fn(&str) -> bool) {
    let folders = kept.names("cache").into_iter();
    let folders: Vec<String> = folders
        .filter(|(_, is_folder)| *is_folder)
        .map(|(name, _)| format!("cache/{name}"))
        .collect();
    let mut files: Vec<(SystemTime, String)> = Vec::new();
    for folder in &folders {
        for (name, _) in kept.names(folder) {
            if counts(&name) {
                let path = format!("{folder}/{name}");
                if let Some(time) = kept.file(&path).modified() {
                    files.push((time, path));
                }
            }
        }
    }
    files.sort();
    let extra = files.len().saturating_sub(most);
    for (_, path) in &files[..extra] {
        kept.file(path).remove();
    }
    for folder in &folders {
        // Only an empty folder is removed.
        kept.remove_empty(folder);
    }
}
