//! The map of the compared point (13a, "The map of the compared point"):
//! the export of the tree of the commit to a temporary folder, the
//! readers of this tool on it, and the cache; and the cleanup of the
//! temporary folders that a stopped process left.

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::{Duration, SystemTime};

use ikarita_core::{CoreMap, PartContent, TreeFacts};
use ikarita_git::{Git, Source};
use ikarita_model::{FORMAT, Map, NAME, Unread};

use super::map_cache;
use crate::code_tree::CodeTree;
use crate::commands::map_of_tree_with;
use crate::errors::ErrorMessage;

/// A temporary folder older than this was left by a stopped process.
const LEFT: Duration = Duration::from_secs(24 * 3600);

/// The map of a commit: all that the change needs of the compared map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OldMap {
    pub map: Map,
    pub contents: Vec<PartContent>,
    /// The folders of its parts, for the removed rows of the list (12d).
    pub tree: TreeFacts,
    /// The files that a reader could not read at this commit (29a).
    pub unread: Vec<Unread>,
}

impl OldMap {
    /// The map as the change reads it: what only the map of now needs is
    /// empty.
    #[must_use]
    pub fn into_core(self) -> CoreMap {
        CoreMap {
            map: self.map,
            contents: self.contents,
            tree: self.tree,
            unread: self.unread,
            reach: Default::default(),
            from_files: Vec::new(),
            flows: Vec::new(),
            tables: Default::default(),
            tables_made: Vec::new(),
        }
    }
}

/// The map of a commit with no part: a commit with nothing to map.
fn empty() -> OldMap {
    OldMap {
        map: Map {
            format: FORMAT,
            parts: Vec::new(),
            relations: Vec::new(),
            not_looked_for: Vec::new(),
            left_out: Vec::new(),
            not_read: Vec::new(),
        },
        contents: Vec::new(),
        tree: TreeFacts::default(),
        unread: Vec::new(),
    }
}

/// The map of the commit (13a): from the cache, or made from the export
/// of its tree and kept. A commit with nothing to map gives an empty map,
/// which is not kept.
///
/// # Errors
///
/// The error of the export, of a reader or of the core (the case "the
/// map of the compared point failed").
pub(super) fn old_map(
    git: &Git,
    top: &Path,
    common: &Path,
    version: &str,
    path: Option<OsString>,
    commit: &str,
) -> Result<OldMap, ErrorMessage> {
    if let Some(cached) = map_cache::read(common, version, commit) {
        return Ok(cached);
    }
    let code = CodeTree::export(git, top, Source::Commit(commit))?;
    let made = map_of_tree_with(&code, path, version);
    // The temporary folder goes now, also after an error.
    drop(code);
    match made {
        Ok((made, _)) => {
            let old = OldMap {
                map: made.map,
                contents: made.contents,
                tree: made.tree,
                unread: made.unread,
            };
            map_cache::write(common, version, commit, &old);
            Ok(old)
        }
        Err(error) if error.code == "nothing-to-map" => Ok(empty()),
        Err(error) => Err(error),
    }
}

/// True for the name of a temporary folder of the tool:
/// `<name>-<16 lowercase hexadecimal digits>`.
fn is_tool_folder(name: &str) -> bool {
    name.strip_prefix(NAME)
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(|hex| {
            hex.len() == 16
                && hex
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        })
}

/// Deletes each temporary folder of the tool in the temporary folder of
/// the system that the user owns and that is older than 24 hours (13a,
/// "The cleanup"). The temporary folder of the system and the user are
/// those of a new temporary folder of the tool. A failure is ignored.
pub(super) fn remove_old_folders(git: &Git, top: &Path) {
    let Ok(probe) = git.temp_folder(top) else {
        return;
    };
    let (Some(base), Ok(meta)) = (probe.path().parent(), fs::metadata(probe.path())) else {
        return;
    };
    let user = meta.uid();
    let Ok(entries) = fs::read_dir(base) else {
        return;
    };
    let now = SystemTime::now();
    for entry in entries.flatten() {
        let path = entry.path();
        if path == probe.path() || !entry.file_name().to_str().is_some_and(is_tool_folder) {
            continue;
        }
        // `symlink_metadata`: a symbolic link is never followed.
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        let old = meta
            .modified()
            .ok()
            .and_then(|time| now.duration_since(time).ok())
            .is_some_and(|age| age > LEFT);
        if meta.is_dir() && meta.uid() == user && old {
            let _ = fs::remove_dir_all(&path);
        }
    }
}
