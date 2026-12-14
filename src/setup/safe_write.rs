//! The writing of a file of the setup (11b, 11c): the new bytes go to a
//! temporary file in the same folder, get their mode, and are renamed onto
//! the file. The tool never writes through a symbolic link: each folder on
//! the way inside the root is a real folder, or does not exist yet.

use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use ikarita_model::NAME;

/// Checks that each folder on the way to the path (from the root) is a
/// real folder or does not exist, and that the path is not a symbolic link
/// or a folder.
///
/// # Errors
///
/// An error that names what is on the way.
pub fn writable_place(root: &Path, path: &str) -> io::Result<()> {
    let mut at = root.to_path_buf();
    let mut pieces: Vec<&str> = path.split('/').collect();
    let name = pieces.pop().unwrap_or(path);
    for piece in pieces {
        at.push(piece);
        match fs::symlink_metadata(&at) {
            Err(_) => return Ok(()),
            Ok(meta) if meta.is_symlink() => {
                return Err(io::Error::other("a folder on its path is a symbolic link"));
            }
            Ok(meta) if !meta.is_dir() => {
                return Err(io::Error::other("a file is where a folder must be"));
            }
            Ok(_) => {}
        }
    }
    match fs::symlink_metadata(at.join(name)) {
        Ok(meta) if meta.is_symlink() => Err(io::Error::other("it is a symbolic link")),
        Ok(meta) if meta.is_dir() => Err(io::Error::other("it is a folder")),
        _ => Ok(()),
    }
}

/// Writes the file at the path (from the root): makes the missing folders,
/// writes a temporary file `.<name>-<16 hexadecimal digits>.tmp` in its
/// folder with the mode, and renames it onto the path.
///
/// # Errors
///
/// The error of the system; the temporary file is deleted.
pub fn write_file(root: &Path, path: &str, bytes: &[u8], mode: u32) -> io::Result<()> {
    writable_place(root, path)?;
    let full = root.join(path);
    let folder = full.parent().unwrap_or(root);
    fs::create_dir_all(folder)?;
    writable_place(root, path)?;
    replace_in(folder, &full, bytes, mode)
}

/// Writes the bytes to a temporary file in the folder, with the mode, and
/// renames it onto the target, which is in the folder.
///
/// # Errors
///
/// The error of the system; the temporary file is deleted.
pub fn replace_in(folder: &Path, target: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
    let mut random = [0u8; 8];
    getrandom::fill(&mut random).map_err(|error| io::Error::other(error.to_string()))?;
    let hex: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
    let temporary = folder.join(format!(".{NAME}-{hex}.tmp"));
    let written = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(bytes)?;
        fs::set_permissions(&temporary, fs::Permissions::from_mode(mode))?;
        fs::rename(&temporary, target)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written
}
