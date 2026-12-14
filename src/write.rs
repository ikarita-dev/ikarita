//! The writing of the map folder (09a, the steps 3, 4 and 6 of the safety
//! rule; 10a, "No partial map"): the new bytes of each map file go to a
//! temporary file in the same folder first; when each of them is written,
//! the tool renames them, deletes the old files, and removes the empty
//! folders. A signal during the writing deletes the temporary files
//! (`stop`).

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use ikarita_core::map_folder;
use ikarita_model::NAME;

use crate::compare::Plan;
use crate::errors::ErrorMessage;
use crate::folder::{is_git_name, real_folders};
use crate::messages::{internal, write_failed};

/// The temporary files and the new folders of the writing that runs now,
/// which a signal deletes. The writing makes each of them and records it
/// under one hold of the lock, and it holds the lock from the first
/// rename to the last delete; the signal handler takes the lock and exits
/// while it holds it. So a signal leaves the old map or the new map, never
/// a mix, and no temporary file (10a, "No partial map").
static PENDING: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

fn pending() -> MutexGuard<'static, Vec<PathBuf>> {
    PENDING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Deletes the recorded temporary files and new empty folders, the last
/// first, and forgets them.
fn remove_all(paths: &mut Vec<PathBuf>) {
    for path in paths.iter().rev() {
        let _ = fs::remove_file(path).or_else(|_| fs::remove_dir(path));
    }
    paths.clear();
}

/// Deletes the temporary files of the writing that runs now, then stops
/// the process with the code while it holds the lock, so that the writing
/// cannot go on (on `SIGINT`, `SIGTERM` and `SIGHUP`, 10a).
pub fn stop(code: i32) -> ! {
    let mut paths = pending();
    remove_all(&mut paths);
    std::process::exit(code);
}

/// The name of a new temporary file (09a):
/// `.<name>-<16 random hexadecimal digits>.tmp`.
fn temporary_name() -> Result<String, ErrorMessage> {
    random_name().map_err(|error| internal(&error.to_string()))
}

/// The name of a new temporary file, with the error of the system.
fn random_name() -> io::Result<String> {
    let mut bytes = [0u8; 8];
    getrandom::fill(&mut bytes)
        .map_err(|error| io::Error::other(format!("no random number for a file name: {error}")))?;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(format!(".{NAME}-{hex}.tmp"))
}

/// Writes the bytes to the file by a new temporary file in the same
/// folder (`.<name>-<16 hexadecimal digits>.tmp`, with the mode), then a
/// rename. The rename never follows a symbolic link at the path. A signal
/// during the write deletes the temporary file; a failure deletes it too.
///
/// # Errors
///
/// The error of the system when the temporary file cannot be made or
/// written, or the rename fails.
pub fn replace_file(path: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let folder = path.parent().unwrap_or(Path::new("."));
    let temporary = folder.join(random_name()?);
    let mut file = {
        let mut held = pending();
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(mode)
            .open(&temporary)?;
        held.push(temporary.clone());
        file
    };
    let written = file
        .write_all(bytes)
        .and_then(|()| file.set_permissions(fs::Permissions::from_mode(mode)))
        .and_then(|()| file.sync_all());
    drop(file);
    let mut held = pending();
    let result = written.and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    held.retain(|other| *other != temporary);
    result
}

/// The error of a path that has a symbolic link on its way: the tool
/// never writes or deletes through one (09a).
fn through_link() -> io::Error {
    io::Error::other("a folder on its path is a symbolic link")
}

/// Writes the folder by the plan.
///
/// # Errors
///
/// `write-failed` for the first file that cannot be written, renamed or
/// deleted. When a temporary file cannot be written, no map file changed.
pub fn write(root: &Path, plan: &Plan) -> Result<(), ErrorMessage> {
    let mut temporary: Vec<(PathBuf, PathBuf, &str)> = Vec::new();
    if let Err(error) = write_temporary(root, plan, &mut temporary) {
        remove_all(&mut pending());
        return Err(error);
    }
    {
        let mut held = pending();
        for (from, to, path) in &temporary {
            let renamed = if real_folders(root, path) {
                fs::rename(from, to)
            } else {
                Err(through_link())
            };
            if let Err(error) = renamed {
                remove_all(&mut held);
                return Err(write_failed(path, &error));
            }
        }
        held.clear();
        for path in &plan.deletes {
            let removed = if real_folders(root, path) {
                fs::remove_file(root.join(path))
            } else {
                Err(through_link())
            };
            match removed {
                Err(error) if error.kind() != io::ErrorKind::NotFound => {
                    return Err(write_failed(path, &error));
                }
                _ => {}
            }
        }
    }
    remove_empty_folders(&root.join(map_folder()));
    Ok(())
}

/// Writes each new or changed map file to a temporary file in its folder,
/// and makes the folders that are missing. Each temporary file and each
/// new folder is in `PENDING` until the renames. The files are not synced
/// to the disk: a sync makes `map` several times slower (09a).
fn write_temporary<'a>(
    root: &Path,
    plan: &'a Plan,
    temporary: &mut Vec<(PathBuf, PathBuf, &'a str)>,
) -> Result<(), ErrorMessage> {
    for (path, bytes) in &plan.writes {
        let failed = |error: io::Error| write_failed(path, &error);
        let target = root.join(path);
        let folder = target.parent().unwrap_or(root).to_path_buf();
        make_folders(root, &folder).map_err(failed)?;
        if !real_folders(root, path) {
            return Err(failed(through_link()));
        }
        let file = folder.join(temporary_name()?);
        let mut handle = {
            let mut held = pending();
            let handle = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&file)
                .map_err(failed)?;
            held.push(file.clone());
            handle
        };
        handle.write_all(bytes).map_err(failed)?;
        temporary.push((file, target, path));
    }
    Ok(())
}

/// Makes the folder and each missing folder above it, inside the root,
/// and records each new one in `PENDING` under the same hold of the lock.
fn make_folders(root: &Path, folder: &Path) -> io::Result<()> {
    let mut missing = Vec::new();
    let mut at = folder;
    while at != root && fs::symlink_metadata(at).is_err() {
        missing.push(at.to_path_buf());
        match at.parent() {
            Some(parent) => at = parent,
            None => break,
        }
    }
    for folder in missing.into_iter().rev() {
        let mut held = pending();
        fs::create_dir(&folder)?;
        held.push(folder);
    }
    Ok(())
}

/// Removes each empty folder inside the folder, the deepest first; never
/// the folder itself. A folder with a file that git ignores stays. The
/// walk never follows a symbolic link and never enters a folder named
/// `.git`: the empty folders of a git repository stay (D71).
fn remove_empty_folders(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_str().is_some_and(is_git_name) {
            continue;
        }
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            let path = entry.path();
            remove_empty_folders(&path);
            // A folder that is not empty is not removed.
            let _ = fs::remove_dir(&path);
        }
    }
}

#[cfg(test)]
mod tests;
