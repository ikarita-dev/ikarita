//! The writing of the map folder (09a, the steps 3, 4 and 6 of the safety
//! rule; 10a, "No partial map"): the new bytes of each map file go to a
//! temporary file in the same folder first; when each of them is written,
//! the tool renames them, deletes the old files, and removes the empty
//! folders. A signal during the writing deletes the temporary files
//! (`cleanup`).

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ikarita_core::map_folder;
use ikarita_model::NAME;

use crate::compare::Plan;
use crate::errors::ErrorMessage;
use crate::messages::{internal, write_failed};

/// The temporary files and the new folders of the writing that runs now,
/// which a signal deletes.
static PENDING: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

fn pending() -> std::sync::MutexGuard<'static, Vec<PathBuf>> {
    PENDING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Deletes each temporary file and each new empty folder of the writing
/// that runs now (on `SIGINT`, `SIGTERM` and `SIGHUP`, 10a).
pub fn cleanup() {
    let mut paths = pending();
    for path in paths.iter().rev() {
        let _ = fs::remove_file(path).or_else(|_| fs::remove_dir(path));
    }
    paths.clear();
}

/// The name of a new temporary file (09a):
/// `.<name>-<16 random hexadecimal digits>.tmp`.
fn temporary_name() -> Result<String, ErrorMessage> {
    let mut bytes = [0u8; 8];
    getrandom::fill(&mut bytes)
        .map_err(|error| internal(&format!("no random number for a file name: {error}")))?;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(format!(".{NAME}-{hex}.tmp"))
}

/// Writes the folder by the plan.
///
/// # Errors
///
/// `write-failed` for the first file that cannot be written, renamed or
/// deleted. When a temporary file cannot be written, no map file changed.
pub fn write(root: &Path, plan: &Plan) -> Result<(), ErrorMessage> {
    let mut temporary: Vec<(PathBuf, PathBuf, &str)> = Vec::new();
    let written = write_temporary(root, plan, &mut temporary);
    if let Err(error) = written {
        cleanup();
        return Err(error);
    }
    for (from, to, path) in &temporary {
        if let Err(error) = fs::rename(from, to) {
            cleanup();
            return Err(write_failed(path, &error));
        }
    }
    pending().clear();
    for path in &plan.deletes {
        match fs::remove_file(root.join(path)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(write_failed(path, &error));
            }
            _ => {}
        }
    }
    remove_empty_folders(&root.join(map_folder()));
    Ok(())
}

/// Writes each new or changed map file to a temporary file in its folder,
/// and makes the folders that are missing. Each temporary file and each
/// new folder is in `PENDING` until the renames.
fn write_temporary<'a>(
    root: &Path,
    plan: &'a Plan,
    temporary: &mut Vec<(PathBuf, PathBuf, &'a str)>,
) -> Result<(), ErrorMessage> {
    for (path, bytes) in &plan.writes {
        let target = root.join(path);
        let folder = target.parent().unwrap_or(root).to_path_buf();
        make_folders(root, &folder).map_err(|error| write_failed(path, &error))?;
        let file = folder.join(temporary_name()?);
        pending().push(file.clone());
        let result = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&file)
            .and_then(|mut handle| handle.write_all(bytes));
        result.map_err(|error| write_failed(path, &error))?;
        temporary.push((file, target, path));
    }
    Ok(())
}

/// Makes the folder and each missing folder above it, inside the root,
/// and records each new one in `PENDING`.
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
        fs::create_dir(&folder)?;
        pending().push(folder);
    }
    Ok(())
}

/// Removes each empty folder inside the folder, the deepest first; never
/// the folder itself. A folder with a file that git ignores stays. The
/// walk never follows a symbolic link.
fn remove_empty_folders(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            let path = entry.path();
            remove_empty_folders(&path);
            // A folder that is not empty is not removed.
            let _ = fs::remove_dir(&path);
        }
    }
}
