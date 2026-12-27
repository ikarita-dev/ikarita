//! The writing of a file of the setup (11b, 11c): the new bytes go to a
//! temporary file in the same folder, get their mode, and are renamed onto
//! the file. The tool never writes through a symbolic link: each folder on
//! the way inside the root is a real folder, or does not exist yet.

use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use ikarita_model::NAME;

use crate::place::Place;
use crate::write::random_name;

/// Checks that each folder on the way to the path (from the root) is a
/// real folder or does not exist, and that the path is not a symbolic link
/// or a folder.
///
/// # Errors
///
/// An error that names what is on the way.
pub fn writable_place(root: &Path, path: &str) -> io::Result<()> {
    match Place::open(root, path) {
        Ok(place) => place.is_for_a_file(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// Writes the file at the path (from the root): makes the missing folders,
/// writes a temporary file `.<name>-<16 hexadecimal digits>.tmp` in its
/// folder with the mode, and renames it onto the path, all through the
/// handle of the folder.
///
/// # Errors
///
/// The error of the system; the temporary file is deleted.
pub fn write_file(root: &Path, path: &str, bytes: &[u8], mode: u32) -> io::Result<()> {
    let place = Place::make(root, path, |_| {})?;
    place.is_for_a_file()?;
    let name = random_name()?;
    let temporary = place.beside(&name)?;
    let written = temporary
        .create_new(bytes, mode)
        .and_then(|file| file.set_permissions(fs::Permissions::from_mode(mode)))
        .and_then(|()| place.take_from(&name));
    if written.is_err() {
        let _ = temporary.remove();
    }
    written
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
