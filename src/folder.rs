//! The files of the map folder `docs/<name>/` (09a, which files are files
//! of the tool): each file of the tree in the folder is a file of
//! the tool, a foreign file, or a temporary file that a run left.

use std::fs;
use std::io;
use std::path::Path;

use crate::guarded::{START, start_inside};
use crate::place::Folders;
use ikarita_core::map_folder;
use ikarita_model::NAME;

/// What a file in the map folder is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A file that the tool wrote (`x-<name>-format`).
    Own,
    /// A description file (29a): people and agents write it with the
    /// command `describe`; `map` never deletes it.
    Descriptions,
    /// A file that the tool did not write. A symbolic link is always one.
    Foreign,
    /// A regular file `.<name>-*.tmp`, left by a run that stopped.
    Temporary,
}

/// One file of the map folder, by its path from the root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderFile {
    pub path: String,
    pub kind: Kind,
    /// The bytes of a file of the tool, as the list read them. None for a
    /// file that is not of the tool or that is larger than the start.
    pub bytes: Option<Vec<u8>>,
}

/// The prefix of each path in the map folder, from the root.
#[must_use]
pub fn prefix() -> String {
    format!("{}/", map_folder())
}

/// True when the file name is the name of a temporary file of the tool.
#[must_use]
pub fn is_temporary_name(name: &str) -> bool {
    name.starts_with(&format!(".{NAME}-")) && name.ends_with(".tmp")
}

/// The files of the tree in the map folder: each path of the list that is
/// in the folder and exists on the disk, with its kind, in the order of
/// the list. Each file is opened one time, and its bytes are also the ones
/// that the plan and `check` compare.
#[must_use]
pub fn listed(root: &Path, paths: &[String]) -> Vec<FolderFile> {
    let prefix = prefix();
    let mut folders = Folders::new(root);
    paths
        .iter()
        .filter(|path| path.starts_with(&prefix))
        .filter_map(|path| {
            let name = path.rsplit('/').next().unwrap_or(path);
            let read = folders.read(path, START);
            let (kind, bytes) = match read.filter(|_| !is_temporary_name(name)) {
                Some(bytes) => (kind_of(path, name, &bytes), Some(bytes)),
                None => (kind(root, path)?, None),
            };
            let whole = |bytes: &Vec<u8>| kind == Kind::Own && bytes.len() as u64 <= START;
            Some(FolderFile {
                path: path.clone(),
                kind,
                bytes: bytes.filter(whole),
            })
        })
        .collect()
}

/// True when `docs`, the map folder and each folder between the map
/// folder and the path (from the root) are real folders, not symbolic
/// links, and none of them holds `.git` (another git repository): then
/// the path names a place inside the map folder of this repository, and
/// the tool can write or delete there.
#[must_use]
pub fn real_folders(root: &Path, path: &str) -> bool {
    let mut at = String::new();
    let mut pieces: Vec<&str> = path.split('/').collect();
    pieces.pop();
    for piece in pieces {
        if !at.is_empty() {
            at.push('/');
        }
        at.push_str(piece);
        let folder = root.join(&at);
        if !fs::symlink_metadata(&folder).is_ok_and(|meta| meta.is_dir())
            || fs::symlink_metadata(folder.join(".git")).is_ok()
        {
            return false;
        }
    }
    true
}

/// True when git can answer for the path (from the root): each folder on
/// the way is a real folder or does not exist yet, so that no symbolic
/// link and nothing else is on the way, and no such folder holds `.git`
/// (a folder or a file), so that the path is not in another git
/// repository: a submodule or a repository inside the working folder.
#[must_use]
pub fn answerable_by_git(root: &Path, path: &str) -> bool {
    let mut at = root.to_path_buf();
    let mut pieces: Vec<&str> = path.split('/').collect();
    pieces.pop();
    for piece in pieces {
        at.push(piece);
        match fs::symlink_metadata(&at) {
            Err(_) => return true,
            Ok(meta) if !meta.is_dir() => return false,
            Ok(_) if fs::symlink_metadata(at.join(".git")).is_ok() => return false,
            Ok(_) => {}
        }
    }
    true
}

/// The kind of the thing at the path (from the root) on the disk, or
/// `None` when nothing is there. A folder (for example a submodule) is
/// foreign. A file under a symbolic link to a folder, or in another git
/// repository, is foreign: it is not inside the map folder of this
/// repository. A file that cannot be read is foreign: the
/// tool never touches it.
#[must_use]
pub fn kind(root: &Path, relative: &str) -> Option<Kind> {
    let path = root.join(relative);
    let meta = fs::symlink_metadata(&path).ok()?;
    if !meta.is_file() || !real_folders(root, relative) {
        return Some(Kind::Foreign);
    }
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    if is_temporary_name(&name) {
        return Some(Kind::Temporary);
    }
    let start = start_inside(root, relative);
    Some(start.map_or(Kind::Foreign, |bytes| kind_of(relative, &name, &bytes)))
}

/// The kind of a regular file by its first bytes.
fn kind_of(path: &str, name: &str, bytes: &[u8]) -> Kind {
    if is_own(name, bytes) {
        Kind::Own
    } else if is_descriptions(path, bytes) {
        Kind::Descriptions
    } else {
        Kind::Foreign
    }
}

/// True for a description file (29a, "The map folder and its files"): a
/// `.toml` in the folder `descriptions/` whose first line starts with the
/// words of the tool.
fn is_descriptions(path: &str, bytes: &[u8]) -> bool {
    path.starts_with(&crate::description_file::folder())
        && path.ends_with(".toml")
        && bytes.starts_with(crate::description_file::HEADER.as_bytes())
}

/// True when the bytes of the file of the name are a file of the tool: a
/// `.md` whose first line is `---` and that has a line that starts with
/// `x-<name>-format:` before the next line `---`; or `.gitattributes`
/// or `.gitignore` whose first line starts with `# x-<name>-format:`. One `\r` at the end
/// of a line does not count, so a file of the tool with CR LF stays one
/// (`check` reports it as `different`).
#[must_use]
pub fn is_own(name: &str, bytes: &[u8]) -> bool {
    let mut lines = bytes
        .split(|byte| *byte == b'\n')
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line));
    let key = format!("x-{NAME}-format:");
    if matches!(name, ".gitattributes" | ".gitignore") {
        let comment = format!("# {key}");
        return lines
            .next()
            .is_some_and(|line| line.starts_with(comment.as_bytes()));
    }
    if !name.ends_with(".md") || lines.next() != Some(b"---") {
        return false;
    }
    for line in lines {
        if line == b"---" {
            return false;
        }
        if line.starts_with(key.as_bytes()) {
            return true;
        }
    }
    false
}

/// True when the file name is `.git` in any letter case: the walks of
/// the map folder never enter such a folder (09a, the safety rule), so
/// that they never delete a file or remove a folder of a git repository.
#[must_use]
pub fn is_git_name(name: &str) -> bool {
    name.eq_ignore_ascii_case(".git")
}

/// What the walk of the map folder finds on the disk, also what git
/// ignores, by the path from the root, sorted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OnDisk {
    /// Each regular file with the name of a temporary file of the tool.
    pub temporary: Vec<String>,
    /// Each folder inside the map folder (not the map folder itself) that
    /// holds `.git`, a folder, a file or a symbolic link: another git
    /// repository (09a, step 1).
    pub repositories: Vec<String>,
}

/// Walks the tree of the map folder on the disk. The walk never follows a
/// symbolic link and never enters a folder named `.git`.
///
/// # Errors
///
/// The error of a folder that cannot be read.
pub fn on_disk(root: &Path) -> io::Result<OnDisk> {
    let mut found = OnDisk::default();
    let top = map_folder();
    let mut folders = vec![top.clone()];
    while let Some(folder) = folders.pop() {
        let entries = match fs::read_dir(root.join(&folder)) {
            Ok(entries) => entries,
            // No folder there, or a file in its place: the check of the
            // safety rule reports it.
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) =>
            {
                continue;
            }
            Err(error) => return Err(error),
        };
        for entry in entries {
            let entry = entry?;
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let path = format!("{folder}/{name}");
            let kind = entry.file_type()?;
            if is_git_name(&name) {
                // On a disk that ignores the letter case, `.GIT` is the
                // `.git` of git.
                let git = fs::symlink_metadata(root.join(&folder).join(".git")).is_ok();
                if git && folder != top && found.repositories.last() != Some(&folder) {
                    found.repositories.push(folder.clone());
                }
            } else if kind.is_dir() {
                folders.push(path);
            } else if kind.is_file() && is_temporary_name(&name) {
                found.temporary.push(path);
            }
        }
    }
    found.temporary.sort();
    found.repositories.sort();
    Ok(found)
}

#[cfg(test)]
mod tests;
