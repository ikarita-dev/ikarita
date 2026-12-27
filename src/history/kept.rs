//! The files that the tool keeps in the git folder: the looks, the maps of
//! commits and the ages (13a, "The files in the git folder"). The git folder
//! can come from somebody else, for example in an archive. So no read, write
//! or delete goes through a symbolic link, and a new file never opens a file
//! that is there.

use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ikarita_model::NAME;
use rustix::fs::OFlags;

use crate::place::Place;
use crate::write::random_name;

/// The most bytes of a kept file. The map of 10 000 files has about 11 MB.
const MOST: u64 = 64_000_000;

/// One kept file, by its path from the folder of the tool.
pub(super) struct Kept<'a> {
    common: &'a Path,
    /// From the common git folder.
    path: String,
}

impl<'a> Kept<'a> {
    pub fn new(common: &'a Path, path: &str) -> Kept<'a> {
        let path = format!("{NAME}/{path}");
        Kept { common, path }
    }

    pub fn full(&self) -> PathBuf {
        self.common.join(&self.path)
    }

    /// The bytes of the file. The size is known before the read.
    ///
    /// # Errors
    ///
    /// `NotFound`; else what is wrong with the file or its folders.
    pub fn read(&self) -> io::Result<Vec<u8>> {
        Place::open(self.common, &self.path)?.read_all(MOST)
    }

    /// The place of the file, with its folders made.
    ///
    /// # Errors
    ///
    /// The error of the system, or what is on the way.
    pub fn place(&self) -> io::Result<Place> {
        Place::make(self.common, &self.path, |_| {})
    }

    /// Writes a new file that only this user can read, and gives it the name:
    /// a reader sees the old file or the new one. `synced` waits for the disk.
    ///
    /// # Errors
    ///
    /// As `place`; then the old file stays.
    pub fn write(&self, bytes: &[u8], synced: bool) -> io::Result<()> {
        if bytes.len() as u64 > MOST {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        let place = self.place()?;
        let name = random_name()?;
        let temporary = place.beside(&name)?;
        let written = temporary
            .create_new(bytes, 0o600)
            .and_then(|file| if synced { file.sync_all() } else { Ok(()) })
            .and_then(|()| place.take_from(&name));
        if written.is_err() {
            let _ = temporary.remove();
        }
        written
    }

    /// Deletes the file; a failure is ignored.
    pub fn remove(&self) {
        let _ = Place::open(self.common, &self.path).and_then(|place| place.remove());
    }

    /// The modification time of the file, when it is a regular one.
    pub fn modified(&self) -> Option<SystemTime> {
        let place = Place::open(self.common, &self.path).ok()?;
        let file = place.open_file(OFlags::RDONLY).ok()??;
        file.metadata().ok()?.modified().ok()
    }

    /// Sets the modification time to now; a failure is ignored.
    pub fn touch(&self) {
        let place = Place::open(self.common, &self.path);
        if let Ok(Some(file)) = place.and_then(|place| place.open_file(OFlags::WRONLY)) {
            let _ = file.set_modified(SystemTime::now());
        }
    }
}

/// The names in a folder of the tool (from the folder of the tool), each with
/// true for a real folder; none when a symbolic link is on the way.
pub(super) fn names(common: &Path, folder: &str) -> Vec<(String, bool)> {
    let place = Place::open(common, &format!("{NAME}/{folder}"));
    place.map(|place| place.entries()).unwrap_or_default()
}

/// Deletes a folder of the tool when it is empty.
pub(super) fn remove_empty(common: &Path, folder: &str) {
    let place = Place::open(common, &format!("{NAME}/{folder}"));
    let _ = place.and_then(|place| place.remove_folder());
}
