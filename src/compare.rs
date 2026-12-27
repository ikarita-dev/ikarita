//! The map files against the folder (09a, "The safety rule"; 10b): the
//! action of each file for `map`, with the checks 1 and 2 of the safety
//! rule, and the group of each file for `check`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;

use ikarita_core::{MapFile, map_folder};

use crate::folder::{FolderFile, Kind, OnDisk, kind};
use crate::guarded::has_bytes;
use crate::messages::Blocked;

mod same_folder;

use same_folder::{inside, same_entry, same_folder};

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
    /// Each file of the tree that is a map file with other letter case,
    /// and that map file (`case_aliases`), sorted.
    pub aliases: Vec<(String, String)>,
}

/// The files of the tree (`listed`) that are a map file (`map_paths`,
/// from the root) with other letter case on a disk that ignores the
/// letter case (10b, step 5), with that map file. A path is such an alias
/// when it differs from the map file only in the case of its name, both
/// are one entry on the disk (`same_entry`), and the listing of their
/// folder does not have the exact name of one of them. On a disk that
/// keeps the case, they are two files, also when the map file is not on
/// the disk yet, and a hard link under another case has both names in
/// the listing.
#[must_use]
pub fn case_aliases(
    root: &Path,
    map_paths: &[String],
    listed: &[FolderFile],
) -> Vec<(String, String)> {
    let by_case: BTreeMap<String, &String> = map_paths
        .iter()
        .map(|path| (path.to_lowercase(), path))
        .collect();
    let mut listings: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut exact = |path: &str| {
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        listings
            .entry(folder.to_owned())
            .or_insert_with(|| {
                fs::read_dir(root.join(folder))
                    .map(|entries| {
                        entries
                            .flatten()
                            .filter_map(|entry| entry.file_name().into_string().ok())
                            .collect()
                    })
                    .unwrap_or_default()
            })
            .contains(name)
    };
    let mut aliases = Vec::new();
    for file in listed {
        let Some(map_path) = by_case.get(&file.path.to_lowercase()) else {
            continue;
        };
        if **map_path != file.path
            && same_entry(root, &file.path, map_path)
            && (!exact(&file.path) || !exact(map_path))
        {
            aliases.push((file.path.clone(), (*map_path).clone()));
        }
    }
    aliases.sort();
    aliases
}

/// The path from the root of a map file.
fn full(file: &MapFile) -> String {
    format!("{}/{}", map_folder(), file.path)
}

/// The bytes of the files of the tool that the list read, by their path.
fn bytes_of(listed: &[FolderFile]) -> HashMap<&str, &[u8]> {
    let read = listed
        .iter()
        .filter_map(|file| Some((file.path.as_str(), file.bytes.as_deref()?)));
    read.collect()
}

/// Makes the plan of `map`, after the checks 1 and 2 of the safety rule.
/// `listed` are the files of the tree in the folder; `disk` what the walk
/// of the folder found; `gitlinks` the gitlinks of the index at `docs`
/// or below it, in any letter case: each counts when it is the folder on
/// the disk (`same_folder`).
///
/// # Errors
///
/// The reason that blocks the map: the folder is not a folder or is in
/// another git repository, or a map file has a foreign file, a folder, or
/// a file in the place of a folder at its path.
pub fn plan(
    root: &Path,
    files: &[MapFile],
    listed: &[FolderFile],
    disk: &OnDisk,
    gitlinks: &[String],
) -> Result<Plan, Blocked> {
    // A `docs` or a map folder that is a file or a symbolic link: the map
    // would be written outside the folder. Another git repository there
    // or inside the map folder: the map would be written into it, and the
    // repository of the command could not commit it.
    let folder = map_folder();
    for path in ["docs", folder.as_str()] {
        match fs::symlink_metadata(root.join(path)) {
            Ok(meta) if meta.is_symlink() => return Err(Blocked::Link(path.to_owned())),
            Ok(meta) if !meta.is_dir() => return Err(Blocked::NotAFolder(path.to_owned())),
            _ => {}
        }
        // A gitlink first, by its path in the index (`Docs`), so that the
        // message names what `git mv` moves.
        if let Some(link) = gitlinks.iter().find(|link| same_folder(root, link, path)) {
            return Err(Blocked::Repository(link.clone()));
        }
        if fs::symlink_metadata(root.join(path).join(".git")).is_ok() {
            return Err(Blocked::Repository(path.to_owned()));
        }
    }
    let repository = gitlinks
        .iter()
        .filter(|link| inside(root, link, &folder))
        .chain(&disk.repositories)
        .min();
    if let Some(path) = repository {
        return Err(Blocked::RepositoryInside(path.clone()));
    }
    let read = bytes_of(listed);
    let mut plan = Plan::default();
    let mut actions = BTreeMap::new();
    for file in files {
        let path = full(file);
        // The list saw a file of the tool with these bytes: nothing to write.
        if read.get(path.as_str()) == Some(&file.bytes.as_slice()) {
            actions.insert(path, Action::Unchanged);
            continue;
        }
        // The tool writes here: look again what is there now.
        check_place(root, &path)?;
        let action = if has_bytes(root, &path, &file.bytes) {
            Action::Unchanged
        } else if fs::symlink_metadata(root.join(&path)).is_ok() {
            Action::Changed
        } else {
            Action::New
        };
        if action != Action::Unchanged {
            plan.writes.push((path.clone(), file.bytes.clone()));
        }
        actions.insert(path, action);
    }
    // On a disk that ignores the letter case, `Readme.md` of the index is
    // the file `README.md`: a delete of it would delete the map file.
    let map_paths: Vec<String> = actions.keys().cloned().collect();
    plan.aliases = case_aliases(root, &map_paths, listed);
    let mut deletes = BTreeSet::new();
    for file in listed {
        if actions.contains_key(&file.path)
            || plan.aliases.iter().any(|(alias, _)| *alias == file.path)
        {
            continue;
        }
        match file.kind {
            Kind::Own | Kind::Temporary => {
                deletes.insert(file.path.clone());
            }
            Kind::Foreign => plan.foreign.push(file.path.clone()),
            Kind::Descriptions => {}
        }
    }
    deletes.extend(disk.temporary.iter().cloned());
    for path in &deletes {
        actions.insert(path.clone(), Action::Deleted);
    }
    plan.deletes = deletes.into_iter().collect();
    plan.foreign.sort();
    plan.actions = actions.into_iter().collect();
    Ok(plan)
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
    let read = bytes_of(listed);
    let is_same = |path: &str, bytes: &[u8]| match read.get(path) {
        Some(found) => *found == bytes,
        None => has_bytes(root, path, bytes),
    };
    let mut found = BTreeMap::new();
    let mut same = 0;
    let mut map_paths = BTreeSet::new();
    for file in files {
        let path = full(file);
        let group = match present.get(path.as_str()) {
            None => Some(Group::Missing),
            Some(Kind::Foreign | Kind::Descriptions) => Some(Group::Foreign),
            Some(_) if different.contains(&path) => Some(Group::Different),
            Some(_) if is_same(&path, &file.bytes) => None,
            Some(_) => Some(Group::Different),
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
            Kind::Descriptions => continue,
            Kind::Foreign => Group::Foreign,
            Kind::Own | Kind::Temporary => Group::Extra,
        };
        found.insert(path.to_owned(), group);
    }
    (found.into_iter().collect(), same)
}

#[cfg(test)]
mod tests;
