//! The map files against the folder (09a, "The safety rule"; 10b): the
//! action of each file for `map`, with the checks 1 and 2 of the safety
//! rule, and the group of each file for `check`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use ikarita_core::{MapFile, map_folder};

use crate::folder::{FolderFile, Kind, kind};
use crate::messages::Blocked;

/// What `map` does with one file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    New,
    Changed,
    Deleted,
    Unchanged,
}

impl Action {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Action::New => "new",
            Action::Changed => "changed",
            Action::Deleted => "deleted",
            Action::Unchanged => "unchanged",
        }
    }
}

/// The plan of `map`: the action of each map file and each deleted file,
/// by its path from the root, the bytes to write, and the foreign files.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// Sorted by path in byte order.
    pub actions: Vec<(String, Action)>,
    /// Each map file that is new or changed: its path from the root and
    /// its bytes, sorted by path.
    pub writes: Vec<(String, Vec<u8>)>,
    /// Each file of the tool that is not a map file, and each temporary
    /// file, sorted by path.
    pub deletes: Vec<String>,
    /// Each foreign file of the folder, sorted by path.
    pub foreign: Vec<String>,
}

/// The path from the root of a map file.
fn full(file: &MapFile) -> String {
    format!("{}/{}", map_folder(), file.path)
}

/// Makes the plan of `map`, after the checks 1 and 2 of the safety rule.
/// `listed` are the files of the tree in the folder; `temporary` the
/// temporary files on the disk.
///
/// # Errors
///
/// The reason that blocks the map: the folder is not a folder, or a map
/// file has a foreign file, a folder, or a file in the place of a folder
/// at its path.
pub fn plan(
    root: &Path,
    files: &[MapFile],
    listed: &[FolderFile],
    temporary: &[String],
) -> Result<Plan, Blocked> {
    // A `docs` or a map folder that is a file or a symbolic link: the map
    // would be written outside the folder.
    let folder = map_folder();
    for path in ["docs", folder.as_str()] {
        match fs::symlink_metadata(root.join(path)) {
            Ok(meta) if meta.is_symlink() => return Err(Blocked::Link(path.to_owned())),
            Ok(meta) if !meta.is_dir() => return Err(Blocked::NotAFolder(path.to_owned())),
            _ => {}
        }
    }
    let mut plan = Plan::default();
    let mut actions = BTreeMap::new();
    for file in files {
        let path = full(file);
        check_place(root, &path)?;
        let action = match fs::read(root.join(&path)) {
            Ok(bytes) if bytes == file.bytes => Action::Unchanged,
            Ok(_) => Action::Changed,
            Err(_) => Action::New,
        };
        if action != Action::Unchanged {
            plan.writes.push((path.clone(), file.bytes.clone()));
        }
        actions.insert(path, action);
    }
    // The device and the inode of each map file that is on the disk: on a
    // disk that ignores the letter case, `Readme.md` of the index is the
    // file `README.md`, and a delete of it would delete the map file.
    let kept: BTreeSet<(u64, u64)> = actions
        .keys()
        .filter_map(|path| identity(root, path))
        .collect();
    let mut deletes = BTreeSet::new();
    for file in listed {
        if actions.contains_key(&file.path)
            || identity(root, &file.path).is_some_and(|id| kept.contains(&id))
        {
            continue;
        }
        match file.kind {
            Kind::Own | Kind::Temporary => {
                deletes.insert(file.path.clone());
            }
            Kind::Foreign => plan.foreign.push(file.path.clone()),
        }
    }
    deletes.extend(temporary.iter().cloned());
    for path in &deletes {
        actions.insert(path.clone(), Action::Deleted);
    }
    plan.deletes = deletes.into_iter().collect();
    plan.foreign.sort();
    plan.actions = actions.into_iter().collect();
    Ok(plan)
}

/// The device and the inode of the file at the path (from the root), with
/// no link followed; `None` when nothing is there.
fn identity(root: &Path, path: &str) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    fs::symlink_metadata(root.join(path))
        .ok()
        .map(|meta| (meta.dev(), meta.ino()))
}

/// The check 2 of the safety rule for the path of one map file: each
/// folder on its way is a folder or nothing, and at the path is nothing or
/// a file of the tool. The disk counts, also a file that git ignores: the
/// tool never changes a file that a person wrote.
fn check_place(root: &Path, path: &str) -> Result<(), Blocked> {
    let folder = map_folder();
    let inside = path.strip_prefix(&format!("{folder}/")).unwrap_or(path);
    let mut at = folder;
    let mut pieces: Vec<&str> = inside.split('/').collect();
    pieces.pop();
    for piece in pieces {
        at = format!("{at}/{piece}");
        match fs::symlink_metadata(root.join(&at)) {
            Ok(meta) if meta.is_symlink() => return Err(Blocked::LinkFolder(at)),
            Ok(meta) if !meta.is_dir() => return Err(Blocked::File(at)),
            Ok(_) => {}
            Err(_) => return Ok(()),
        }
    }
    match fs::symlink_metadata(root.join(path)) {
        Ok(meta) if meta.is_dir() => Err(Blocked::Folder(path.to_owned())),
        Ok(_) if kind(root, path) != Some(Kind::Own) => Err(Blocked::Foreign(path.to_owned())),
        _ => Ok(()),
    }
}

/// A group of `check` (09a).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Different,
    Missing,
    Extra,
    Foreign,
}

impl Group {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Group::Different => "different",
            Group::Missing => "missing",
            Group::Extra => "extra",
            Group::Foreign => "foreign",
        }
    }
}

/// The groups of `check`: each file in a group, sorted by path, and the
/// number of map files with equal bytes. Only the files of the tree count
/// (`listed`). `different` names map files that are in the group whatever
/// their bytes (the README of an older map).
#[must_use]
pub fn groups(
    root: &Path,
    files: &[MapFile],
    listed: &[FolderFile],
    different: &[String],
) -> (Vec<(String, Group)>, usize) {
    let present: BTreeMap<&str, Kind> = listed
        .iter()
        .map(|file| (file.path.as_str(), file.kind))
        .collect();
    let mut found = BTreeMap::new();
    let mut same = 0;
    let mut map_paths = BTreeSet::new();
    for file in files {
        let path = full(file);
        let group = match present.get(path.as_str()) {
            None => Some(Group::Missing),
            Some(Kind::Foreign) => Some(Group::Foreign),
            Some(_) if different.contains(&path) => Some(Group::Different),
            Some(_) => match fs::read(root.join(&path)) {
                Ok(bytes) if bytes == file.bytes => None,
                _ => Some(Group::Different),
            },
        };
        match group {
            Some(group) => {
                found.insert(path.clone(), group);
            }
            None => same += 1,
        }
        map_paths.insert(path);
    }
    for (path, kind) in present {
        if map_paths.contains(path) {
            continue;
        }
        let group = match kind {
            Kind::Foreign => Group::Foreign,
            Kind::Own | Kind::Temporary => Group::Extra,
        };
        found.insert(path.to_owned(), group);
    }
    (found.into_iter().collect(), same)
}

#[cfg(test)]
mod tests;
