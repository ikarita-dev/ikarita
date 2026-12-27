//! The cache of the map of a commit (13a, "The cache"):
//! `<common>/<name>/cache/<tool version>/<commit>.json`, read only when it
//! is valid and of this version, written with a rename, at most 50 files.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ikarita_core::{FileHash, PartContent, TreeFacts};
use ikarita_model::{FORMAT, Map, StableName, Unread};
use serde::{Deserialize, Serialize};

use super::looks::{is_full_commit, tool_folder};
use super::old_map::OldMap;
use crate::guarded::read_kept;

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

/// The cache folder of the tool: `<common>/<name>/cache`.
#[must_use]
pub fn cache_root(common: &Path) -> PathBuf {
    tool_folder(common).join("cache")
}

fn cache_path(common: &Path, version: &str, commit: &str) -> PathBuf {
    cache_root(common)
        .join(version)
        .join(format!("{commit}.json"))
}

/// The kept map of the commit, when its file is valid; the read sets the
/// modification time of the file to now.
pub(super) fn read(common: &Path, version: &str, commit: &str) -> Option<OldMap> {
    let path = cache_path(common, version, commit);
    let file: CacheFile = serde_json::from_slice(&read_kept(&path).ok()?).ok()?;
    if file.cache != CACHE || file.tool != version || file.commit != commit {
        return None;
    }
    // A build from source can have the version of an older format (02c).
    if file.map.format != FORMAT {
        return None;
    }
    touch(&path);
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

/// Sets the modification time of a file to now; a failure is ignored.
pub(super) fn touch(path: &Path) {
    if let Ok(file) = File::options().write(true).open(path) {
        let _ = file.set_modified(SystemTime::now());
    }
}

/// Keeps the map of the commit, then deletes the oldest maps over the
/// limit. A failure is ignored: the cache never stops a command.
pub(super) fn write(common: &Path, version: &str, commit: &str, old: &OldMap) {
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
    write_renamed(&cache_path(common, version, commit), &bytes);
    prune(&cache_root(common), MOST, |name| {
        name.strip_suffix(".json").is_some_and(is_full_commit)
    });
}

/// Writes the bytes to `<path>.tmp-<process id>`, then renames it to the
/// path. A failure is ignored.
pub(super) fn write_renamed(path: &Path, bytes: &[u8]) {
    let Some(folder) = path.parent() else {
        return;
    };
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(".tmp-{}", std::process::id()));
    let temporary = PathBuf::from(temporary);
    let written = fs::create_dir_all(folder)
        .and_then(|()| fs::write(&temporary, bytes))
        .and_then(|()| fs::rename(&temporary, path));
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
}

/// Deletes the oldest files (by modification time) whose name `counts`,
/// in all version folders of the cache, until at most `most` stay; then
/// deletes each empty version folder.
pub(super) fn prune(root: &Path, most: usize, counts: impl Fn(&str) -> bool) {
    let Ok(folders) = fs::read_dir(root) else {
        return;
    };
    let folders: Vec<PathBuf> = folders.flatten().map(|entry| entry.path()).collect();
    let mut files: Vec<(SystemTime, PathBuf)> = Vec::new();
    for folder in &folders {
        let Ok(entries) = fs::read_dir(folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let counted = name.to_str().is_some_and(&counts);
            let meta = entry.metadata();
            if let (true, Ok(meta)) = (counted, meta)
                && meta.is_file()
            {
                let time = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                files.push((time, entry.path()));
            }
        }
    }
    files.sort();
    let extra = files.len().saturating_sub(most);
    for (_, path) in &files[..extra] {
        let _ = fs::remove_file(path);
    }
    for folder in &folders {
        // Only an empty folder is removed.
        let _ = fs::remove_dir(folder);
    }
}
