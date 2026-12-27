//! The files that the tool keeps in the git folder: the looks, the maps of
//! commits and the ages (13a, "The files in the git folder"). The git folder
//! can come from somebody else, for example in an archive. So no read, write
//! or delete goes through a symbolic link, and a new file never opens a file
//! that is there. The first line of each file is its code with the secret of
//! the user (D1103): a file that this user did not write counts as missing.

use ikarita_git::{Git, GitError};
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ikarita_model::NAME;
use rustix::fs::OFlags;

use crate::place::Place;
use crate::secret::{LENGTH, Secret, cache_folder};
use crate::write::random_name;

/// The most bytes of a kept file. The map of 10 000 files has about 11 MB.
const MOST: u64 = 64_000_000;

/// The kept files of one clone.
#[derive(Clone, Debug)]
pub struct KeptFiles {
    /// The common git folder.
    common: PathBuf,
    /// None: this run keeps nothing, and reads nothing that is kept.
    secret: Option<Secret>,
}

/// One kept file, by its path from the folder of the tool.
pub(crate) struct Kept<'a> {
    files: &'a KeptFiles,
    /// From the common git folder.
    path: String,
}

impl KeptFiles {
    #[must_use]
    pub fn new(common: PathBuf, secret: Option<Secret>) -> KeptFiles {
        KeptFiles { common, secret }
    }

    /// The kept files of the clone of the worktree at `top`, with the secret
    /// of the user of the environment of git.
    ///
    /// # Errors
    ///
    /// The failure of git.
    pub fn of(git: &Git, top: &Path) -> Result<KeptFiles, GitError> {
        let common = git.common_dir(top)?;
        let folder = std::env::current_dir().ok();
        let cache = folder.and_then(|folder| cache_folder(git.env(), &folder));
        let secret = cache.and_then(|cache| Secret::in_cache(&cache, &[top, &common]));
        Ok(KeptFiles::new(common, secret))
    }

    /// The common git folder of the clone.
    #[must_use]
    pub fn common(&self) -> &Path {
        &self.common
    }

    /// False when this run has no secret.
    #[must_use]
    pub fn keeps(&self) -> bool {
        self.secret.is_some()
    }

    pub(crate) fn file(&self, path: &str) -> Kept<'_> {
        let path = format!("{NAME}/{path}");
        Kept { files: self, path }
    }

    /// The names in a folder of the tool (from the folder of the tool), each
    /// with true for a real folder; none when a symbolic link is on the way.
    pub(crate) fn names(&self, folder: &str) -> Vec<(String, bool)> {
        let place = Place::open(&self.common, &format!("{NAME}/{folder}"));
        place.map(|place| place.entries()).unwrap_or_default()
    }

    /// Deletes a folder of the tool when it is empty.
    pub(crate) fn remove_empty(&self, folder: &str) {
        let place = Place::open(&self.common, &format!("{NAME}/{folder}"));
        let _ = place.and_then(|place| place.remove_folder());
    }
}

/// The first bytes of what a code is for.
const LABEL: &[u8] = b"kept file 1";

impl Kept<'_> {
    pub fn full(&self) -> PathBuf {
        self.files.common.join(&self.path)
    }

    /// The bytes of the file, when this user wrote them at this path. The
    /// size is known before the read.
    ///
    /// # Errors
    ///
    /// `NotFound`, also for a file with no code of this user; else what is
    /// wrong with the file or its folders.
    pub fn read(&self) -> io::Result<Vec<u8>> {
        let missing = || io::Error::from(io::ErrorKind::NotFound);
        let secret = self.files.secret.as_ref().ok_or_else(missing)?;
        let mut bytes = Place::open(&self.files.common, &self.path)?.read_all(MOST)?;
        // The code comes first, in one line.
        let content = CODE + 1;
        let (Some(code), Some(rest)) = (bytes.get(..CODE), bytes.get(content..)) else {
            return Err(missing());
        };
        let code = from_hex(code).ok_or_else(missing)?;
        if !secret.is_code(&[LABEL, self.path.as_bytes(), rest], &code) {
            return Err(missing());
        }
        bytes.drain(..content);
        Ok(bytes)
    }

    /// The place of the file, with its folders made.
    ///
    /// # Errors
    ///
    /// The error of the system, or what is on the way.
    pub fn place(&self) -> io::Result<Place> {
        Place::make(&self.files.common, &self.path, |_| {})
    }

    /// Writes a new file that only this user can read, and gives it the name:
    /// a reader sees the old file or the new one. `synced` waits for the disk.
    /// With no secret, it writes nothing.
    ///
    /// # Errors
    ///
    /// As `place`; then the old file stays.
    pub fn write(&self, bytes: &[u8], synced: bool) -> io::Result<()> {
        let code = self.files.secret.as_ref();
        let code = code.and_then(|secret| secret.code(&[LABEL, self.path.as_bytes(), bytes]));
        let Some(code) = code else {
            return Ok(());
        };
        let mut signed = to_hex(&code).into_bytes();
        signed.push(b'\n');
        signed.extend_from_slice(bytes);
        if signed.len() as u64 > MOST {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        let place = self.place()?;
        let name = random_name()?;
        let temporary = place.beside(&name)?;
        let written = temporary
            .create_new(&signed, 0o600)
            .and_then(|file| if synced { file.sync_all() } else { Ok(()) })
            .and_then(|()| place.take_from(&name));
        if written.is_err() {
            let _ = temporary.remove();
        }
        written
    }

    /// Deletes the file; a failure is ignored.
    pub fn remove(&self) {
        let _ = Place::open(&self.files.common, &self.path).and_then(|place| place.remove());
    }

    /// The modification time of the file, when it is a regular one.
    pub fn modified(&self) -> Option<SystemTime> {
        self.time_and_size().map(|(time, _)| time)
    }

    /// The modification time and the bytes of the file, when it is a regular
    /// one.
    pub fn time_and_size(&self) -> Option<(SystemTime, u64)> {
        let place = Place::open(&self.files.common, &self.path).ok()?;
        let file = place.open_file(OFlags::RDONLY).ok()??;
        let meta = file.metadata().ok()?;
        Some((meta.modified().ok()?, meta.len()))
    }

    /// Sets the modification time to now; a failure is ignored.
    pub fn touch(&self) {
        let place = Place::open(&self.files.common, &self.path);
        if let Ok(Some(file)) = place.and_then(|place| place.open_file(OFlags::WRONLY)) {
            let _ = file.set_modified(SystemTime::now());
        }
    }
}

/// The digits of a code.
const CODE: usize = 2 * LENGTH;

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn from_hex(digits: &[u8]) -> Option<Vec<u8>> {
    let digit = |byte: u8| char::from(byte).to_digit(16);
    let pair = |pair: &[u8]| {
        let [high, low] = pair else { return None };
        u8::try_from(digit(*high)? * 16 + digit(*low)?).ok()
    };
    digits.chunks(2).map(pair).collect()
}
